// ! Where the main window was: its size, its place and whether it was maximised, kept between two
// starts. Written once the window settles, not at exit: a crash or an update restart keeps it too.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Monitor, Runtime, WebviewWindow, WindowEvent};
use tokio::sync::{oneshot, Notify};

use crate::sync::locked;

const FILE: &str = "window.json";
// ! A maximised window tells its new size before it says it is maximised: read in between, that
// size would pass for the one to go back to.
const SETTLED_AFTER: Duration = Duration::from_millis(300);

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
struct Point {
    x: f64,
    y: f64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
struct Extent {
    width: f64,
    height: f64,
}

// ! Sizes are free of the display scale, so 100 % and 150 % screens give the same window.
// Positions are in the desktop's own coordinates (`units_per_point`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
struct Place {
    content: Extent,
    // ! What the title bar and the borders add to `content`: unknown on Linux until the window shows.
    #[serde(default)]
    frame: Extent,
    // ! None where the system does not tell (Wayland).
    position: Option<Point>,
    #[serde(default)]
    maximized: bool,
}

impl Place {
    fn is_sound(&self) -> bool {
        let positive = |value: f64| value.is_finite() && value > 0.0;

        positive(self.content.width) && positive(self.content.height)
    }
}

// ! The part of a screen a window may cover, without the taskbar.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Screen {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    // ! The desktop's units one unit of a size takes on this screen.
    units: f64,
}

// ! Windows places windows in pixels, whatever each screen's scale; the others in scaled units.
fn units_per_point(scale: f64) -> f64 {
    if cfg!(windows) {
        scale
    } else {
        1.0
    }
}

// ! On Windows, the frame counts invisible borders (left, right and bottom) that may hang off a
// screen: a window against its edge has them there.
fn invisible_border(frame: Extent) -> f64 {
    if cfg!(windows) {
        frame.width / 2.0
    } else {
        0.0
    }
}

impl Screen {
    fn of(monitor: &Monitor) -> Self {
        let area = monitor.work_area();
        let scale = monitor.scale_factor();
        let units = units_per_point(scale);
        let of_pixels = |pixels: f64| pixels * units / scale;

        Self {
            x: of_pixels(f64::from(area.position.x)),
            y: of_pixels(f64::from(area.position.y)),
            width: of_pixels(f64::from(area.size.width)),
            height: of_pixels(f64::from(area.size.height)),
            units,
        }
    }

    fn surface(&self) -> f64 {
        self.width * self.height
    }

    fn shared_with(&self, other: &Self) -> f64 {
        let along = |start: f64, length: f64, other_start: f64, other_length: f64| {
            ((start + length).min(other_start + other_length) - start.max(other_start)).max(0.0)
        };

        along(self.x, self.width, other.x, other.width)
            * along(self.y, self.height, other.y, other.height)
    }
}

// ! What shows of the window, on a screen of these `units`.
fn shown(place: &Place, at: Point, units: f64) -> Screen {
    let border = invisible_border(place.frame);

    Screen {
        x: at.x + border * units,
        y: at.y,
        width: (place.content.width + place.frame.width - 2.0 * border) * units,
        height: (place.content.height + place.frame.height - border) * units,
        units,
    }
}

// ! The place the window opens at: the saved one as long as the screens still show all of it, else
// whole on the screen that had most of it, or in the middle of the first one.
fn fitted(place: Place, screens: &[Screen]) -> Place {
    let Some(first) = screens.first() else {
        return place;
    };
    let kept = place.position.and_then(|at| {
        screens
            .iter()
            .map(|screen| (screen, screen.shared_with(&shown(&place, at, screen.units))))
            .filter(|(_, shared)| *shared > 0.0)
            .max_by(|(_, a), (_, b)| a.total_cmp(b))
            .map(|(screen, _)| (screen, at))
    });

    if let Some((screen, at)) = kept {
        let window = shown(&place, at, screen.units);
        let covered: f64 = screens
            .iter()
            .map(|screen| screen.shared_with(&window))
            .sum();

        // ! One pixel off, all around: a size read back from a scaled screen is rounded.
        if covered >= window.surface() - 2.0 * (window.width + window.height) {
            return place;
        }
    }

    let screen = kept.map_or(first, |(screen, _)| screen);
    let border = invisible_border(place.frame);
    let mut fitted = place;

    fitted.content.width = place
        .content
        .width
        .min(screen.width / screen.units - place.frame.width + 2.0 * border);
    fitted.content.height = place
        .content
        .height
        .min(screen.height / screen.units - place.frame.height + border);

    let size = shown(&fitted, Point { x: 0.0, y: 0.0 }, screen.units);
    let room = Point {
        x: (screen.width - size.width).max(0.0),
        y: (screen.height - size.height).max(0.0),
    };
    let inside = kept.map_or(
        Point {
            x: room.x / 2.0,
            y: room.y / 2.0,
        },
        |(_, at)| Point {
            x: (at.x + border * screen.units - screen.x).clamp(0.0, room.x),
            y: (at.y - screen.y).clamp(0.0, room.y),
        },
    );

    fitted.position = Some(Point {
        x: screen.x + inside.x - border * screen.units,
        y: screen.y + inside.y,
    });

    fitted
}

struct Keeper {
    file: PathBuf,
    place: Mutex<Place>,
    changed: Notify,
}

impl Keeper {
    fn keep(&self, place: Place) {
        let mut kept = locked(&self.place);

        if *kept == place {
            return;
        }

        let written = serde_json::to_vec(&place)
            .map_err(std::io::Error::from)
            .and_then(|text| crate::fs::replace_private(&self.file, &text));

        match written {
            Ok(()) => *kept = place,
            Err(error) => tracing::warn!("the window's place could not be saved: {error}"),
        }
    }
}

// ! Puts the window back where it was, then follows it. Called in `setup`, before the window first
// shows, so it never appears at another size; a window that starts hidden is placed all the same.
pub fn restore_and_keep<R: Runtime>(window: &WebviewWindow<R>, data_dir: &std::path::Path) {
    let file = data_dir.join(FILE);
    let saved = read(&file);

    if let Some(saved) = saved {
        if let Err(error) = system::apply(window, &fitted(saved, &screens(window))) {
            tracing::warn!("the window could not be put back in its place: {error}");
        }
    }

    let place = match saved.map_or_else(|| system::measure(window), Ok) {
        Ok(place) => place,
        Err(error) => {
            tracing::warn!("the window's place is not kept: {error}");

            return;
        }
    };
    let keeper = Arc::new(Keeper {
        file,
        place: Mutex::new(place),
        changed: Notify::new(),
    });

    window.app_handle().manage(keeper.clone());

    let followed = window.clone();

    window.on_window_event({
        let keeper = keeper.clone();

        move |event| match event {
            WindowEvent::Moved(_)
            | WindowEvent::Resized(_)
            | WindowEvent::ScaleFactorChanged { .. } => keeper.changed.notify_one(),
            WindowEvent::CloseRequested { .. } => save(&followed, &keeper),
            _ => {}
        }
    });
    tauri::async_runtime::spawn(follow(window.clone(), keeper));
}

async fn follow<R: Runtime>(window: WebviewWindow<R>, keeper: Arc<Keeper>) {
    loop {
        keeper.changed.notified().await;

        while tokio::time::timeout(SETTLED_AFTER, keeper.changed.notified())
            .await
            .is_ok()
        {}

        let (tell, told) = oneshot::channel();
        let (measured, known) = (window.clone(), keeper.clone());
        let asked = window.run_on_main_thread(move || {
            let _ = tell.send(current(&measured, &known));
        });

        if asked.is_err() {
            return;
        }

        if let Ok(Some(place)) = told.await {
            let keeper = keeper.clone();
            let _ = tokio::task::spawn_blocking(move || keeper.keep(place)).await;
        }
    }
}

// ! The last change made before the window hides for good, asked for before it does.
pub(super) fn save_before_hiding<R: Runtime>(app: &AppHandle<R>, window: &WebviewWindow<R>) {
    let Some(keeper) = app.try_state::<Arc<Keeper>>() else {
        return;
    };
    let (keeper, measured) = (keeper.inner().clone(), window.clone());
    let _ = window.run_on_main_thread(move || save(&measured, &keeper));
}

fn save<R: Runtime>(window: &WebviewWindow<R>, keeper: &Keeper) {
    if let Some(place) = current(window, keeper) {
        keeper.keep(place);
    }
}

// ! None while the window is hidden, minimised or full screen: none of those is a place to go back to.
// A maximised one keeps the size and the position it had before.
fn current<R: Runtime>(window: &WebviewWindow<R>, keeper: &Keeper) -> Option<Place> {
    let place = (|| {
        if !window.is_visible()? || window.is_minimized()? || window.is_fullscreen()? {
            return Ok(None);
        }

        if window.is_maximized()? {
            return Ok(Some(Place {
                maximized: true,
                ..*locked(&keeper.place)
            }));
        }

        system::measure(window).map(Some)
    })();

    match place {
        Ok(place) => place.filter(Place::is_sound),
        Err(error) => {
            tracing::debug!("the window's place could not be read: {error}");

            None
        }
    }
}

fn read(file: &std::path::Path) -> Option<Place> {
    let text = match std::fs::read(file) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() != std::io::ErrorKind::NotFound {
                tracing::warn!("the window's place could not be read: {error}");
            }

            return None;
        }
    };

    match serde_json::from_slice::<Place>(&text) {
        Ok(place) => Some(place).filter(Place::is_sound),
        Err(error) => {
            tracing::warn!("the window's saved place is not valid, it is left out: {error}");

            None
        }
    }
}

// ! The screen a window without a place opens on comes first: the main one, or where the system
// picks it alone (Wayland), the largest, so the size is only cut when no screen can hold it.
fn screens<R: Runtime>(window: &WebviewWindow<R>) -> Vec<Screen> {
    let mut screens: Vec<Screen> = window
        .available_monitors()
        .unwrap_or_default()
        .iter()
        .map(Screen::of)
        .filter(|screen| screen.surface() > 0.0)
        .collect();

    if system::places_windows(window) {
        if let Ok(Some(main)) = window.primary_monitor() {
            let main = Screen::of(&main);

            screens.sort_by_key(|screen| *screen != main);
        }
    } else {
        screens.sort_by(|a, b| b.surface().total_cmp(&a.surface()));
    }

    screens
}

// ! GTK itself, not Tauri's window: Tauri reads a size with the title bar GNOME's windows draw
// themselves and sets one without it, so the window would grow at each start; and it maximises
// only once the window shows.
#[cfg(target_os = "linux")]
mod system {
    use gtk::gdk::prelude::DisplayExtManual;
    use gtk::prelude::{GtkWindowExt, WidgetExt};
    use tauri::{Runtime, WebviewWindow};

    use super::{Extent, Place, Point};

    pub(super) fn places_windows<R: Runtime>(window: &WebviewWindow<R>) -> bool {
        window
            .gtk_window()
            .is_ok_and(|window| !window.display().backend().is_wayland())
    }

    pub(super) fn measure<R: Runtime>(window: &WebviewWindow<R>) -> tauri::Result<Place> {
        let gtk_window = window.gtk_window()?;
        let (width, height) = gtk_window.size();
        let content = Extent {
            width: f64::from(width),
            height: f64::from(height),
        };
        let frame = gtk_window.window().map_or(Extent::default(), |window| {
            let outer = window.frame_extents();

            Extent {
                width: (f64::from(outer.width()) - content.width).max(0.0),
                height: (f64::from(outer.height()) - content.height).max(0.0),
            }
        });
        let position = (gtk_window.is_mapped() && places_windows(window)).then(|| {
            let (x, y) = gtk_window.position();

            Point {
                x: f64::from(x),
                y: f64::from(y),
            }
        });

        Ok(Place {
            content,
            frame,
            position,
            maximized: gtk_window.is_maximized(),
        })
    }

    pub(super) fn apply<R: Runtime>(window: &WebviewWindow<R>, place: &Place) -> tauri::Result<()> {
        let gtk_window = window.gtk_window()?;

        gtk_window.resize(
            place.content.width.round() as i32,
            place.content.height.round() as i32,
        );

        if let Some(position) = place.position {
            gtk_window.move_(position.x.round() as i32, position.y.round() as i32);
        }

        if place.maximized {
            gtk_window.maximize();
        }

        Ok(())
    }
}

#[cfg(not(target_os = "linux"))]
mod system {
    use tauri::{LogicalPosition, LogicalSize, PhysicalPosition, Position, Runtime, WebviewWindow};

    use super::{units_per_point, Extent, Place, Point};

    pub(super) fn places_windows<R: Runtime>(_window: &WebviewWindow<R>) -> bool {
        true
    }

    pub(super) fn measure<R: Runtime>(window: &WebviewWindow<R>) -> tauri::Result<Place> {
        let scale = window.scale_factor()?;
        let content = window.inner_size()?.to_logical::<f64>(scale);
        let outer = window.outer_size()?.to_logical::<f64>(scale);
        let position = window.outer_position()?;
        let of_pixels = |pixels: i32| f64::from(pixels) * units_per_point(scale) / scale;

        Ok(Place {
            content: Extent {
                width: content.width,
                height: content.height,
            },
            frame: Extent {
                width: (outer.width - content.width).max(0.0),
                height: (outer.height - content.height).max(0.0),
            },
            position: Some(Point {
                x: of_pixels(position.x),
                y: of_pixels(position.y),
            }),
            maximized: window.is_maximized()?,
        })
    }

    pub(super) fn apply<R: Runtime>(window: &WebviewWindow<R>, place: &Place) -> tauri::Result<()> {
        let position = place.position.map(|position| {
            if cfg!(windows) {
                Position::Physical(PhysicalPosition::new(
                    position.x.round() as i32,
                    position.y.round() as i32,
                ))
            } else {
                Position::Logical(LogicalPosition::new(position.x, position.y))
            }
        });

        // ! First, so the size is worked out at the scale of the screen the window opens on; again
        // after, since Windows shifts a window whose scale changes.
        if let Some(position) = position {
            window.set_position(position)?;
        }

        window.set_size(LogicalSize::new(place.content.width, place.content.height))?;

        if let Some(position) = position {
            window.set_position(position)?;
        }

        if place.maximized {
            window.maximize()?;
        }

        Ok(())
    }
}
