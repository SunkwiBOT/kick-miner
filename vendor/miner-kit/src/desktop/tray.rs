use tauri::menu::{Menu, MenuBuilder, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Runtime};

const MENU_OPEN: &str = "open";
const MENU_QUIT: &str = "quit";

const TEXT_OPEN: &str = "tray_open";
const TEXT_QUIT: &str = "tray_quit";
const TEXT_SIGN_IN_REQUIRED: &str = "tray_sign_in_required";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrayView {
    pub language: &'static str,
    pub sign_in_required: bool,
}

// ! The tray icon: a left click or "Open" shows the window, "Quit" quits;
// the tooltip is the app's name, with a note while an account needs a new
// sign-in. `text` is the app's translation of a key in a language.
pub struct Tray<R: Runtime> {
    pub id: &'static str,
    pub app_name: &'static str,
    pub text: fn(&str, &str) -> String,
    pub open: fn(&AppHandle<R>),
    pub quit: fn(&AppHandle<R>),
}

impl<R: Runtime> Tray<R> {
    pub fn install(&self, app: &AppHandle<R>, language: &str) -> tauri::Result<()> {
        let (open, quit) = (self.open, self.quit);
        let mut builder = TrayIconBuilder::with_id(self.id)
            .tooltip(self.tooltip(language, false))
            .menu(&self.menu(app, language)?)
            .show_menu_on_left_click(false)
            .on_menu_event(move |app, event| match event.id().as_ref() {
                MENU_OPEN => open(app),
                MENU_QUIT => quit(app),
                _ => {}
            })
            .on_tray_icon_event(move |tray, event| {
                if let TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } = event
                {
                    open(tray.app_handle());
                }
            });

        if let Some(icon) = app.default_window_icon().cloned() {
            builder = builder.icon(icon);
        }

        builder.build(app)?;

        Ok(())
    }

    pub fn show(&self, app: &AppHandle<R>, before: Option<TrayView>, view: TrayView) {
        let Some(tray) = app.tray_by_id(self.id) else {
            return;
        };

        if before.map(|before| before.language) != Some(view.language) {
            match self.menu(app, view.language) {
                Ok(menu) => {
                    let _ = tray.set_menu(Some(menu));
                }
                Err(error) => tracing::warn!("the tray menu could not be rebuilt: {error}"),
            }
        }

        let _ = tray.set_tooltip(Some(self.tooltip(view.language, view.sign_in_required)));
    }

    fn menu(&self, app: &AppHandle<R>, language: &str) -> tauri::Result<Menu<R>> {
        MenuBuilder::new(app)
            .item(&MenuItem::with_id(
                app,
                MENU_OPEN,
                (self.text)(language, TEXT_OPEN),
                true,
                None::<&str>,
            )?)
            .separator()
            .item(&MenuItem::with_id(
                app,
                MENU_QUIT,
                (self.text)(language, TEXT_QUIT),
                true,
                None::<&str>,
            )?)
            .build()
    }

    fn tooltip(&self, language: &str, sign_in_required: bool) -> String {
        if !sign_in_required {
            return self.app_name.to_owned();
        }

        format!(
            "{}: {}",
            self.app_name,
            (self.text)(language, TEXT_SIGN_IN_REQUIRED)
        )
    }
}
