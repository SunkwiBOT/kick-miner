// ! `tauri-plugin-opener` runs `xdg-open` without an XDG activation token, so on
// Wayland an already-running browser opens the tab but never comes to the front:
// a `gdk::AppLaunchContext` built from the clicked window requests a real one,
// with the plugin as the fallback and the only path on Windows and macOS.
//
// ! `gtk::current_event_time()` runs inside the queued main-thread task below, not inside
// a real GTK event handler, so it returns 0 ("now"), never the click's actual event time.

use tauri::{Runtime, Url, WebviewWindow};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenFailure {
    // ! Not an https address, or not one of the app's.
    Refused,
    // ! The system could not open it.
    Failed,
}

// ! `tauri::Url` follows WHATWG, not a hand-rolled split: `https://evil.example\@github.com/`
// parses to host `evil.example`, matching a real browser, where a naive
// scheme/host split would see `github.com` past the `@`.
pub fn https_url(url: &str) -> Result<Url, OpenFailure> {
    Url::parse(url)
        .ok()
        .filter(|parsed| parsed.scheme() == "https")
        .ok_or(OpenFailure::Refused)
}

pub fn host_of(url: &str) -> Result<String, OpenFailure> {
    https_url(url)?
        .host_str()
        .map(str::to_owned)
        .ok_or(OpenFailure::Refused)
}

// ! An https address whose host is exactly one of `allowed_hosts`.
pub fn within(url: &str, allowed_hosts: &[String]) -> Result<(), OpenFailure> {
    let host = host_of(url)?;

    if allowed_hosts.contains(&host) {
        Ok(())
    } else {
        Err(OpenFailure::Refused)
    }
}

// ! GTK only works on the main thread (it panics anywhere else), and an async
// command runs on a worker: the launch is handed to the main thread and its
// result awaited here.
#[cfg(target_os = "linux")]
pub fn open<R: Runtime>(window: &WebviewWindow<R>, url: &str) -> Result<(), OpenFailure> {
    let (sender, receiver) = std::sync::mpsc::channel();
    let main_window = window.clone();
    let target = url.to_owned();
    let queued = window.run_on_main_thread(move || {
        let _ = sender.send(open_via_gtk(&main_window, &target));
    });
    let launched = match queued {
        Ok(()) => receiver
            .recv()
            .unwrap_or_else(|_| Err("the main thread dropped the launch".to_owned())),
        Err(error) => Err(error.to_string()),
    };

    match launched {
        Ok(()) => Ok(()),
        Err(reason) => {
            tracing::warn!("opening a link through GTK failed, falling back: {reason}");
            open_via_plugin(window, url)
        }
    }
}

#[cfg(not(target_os = "linux"))]
pub fn open<R: Runtime>(window: &WebviewWindow<R>, url: &str) -> Result<(), OpenFailure> {
    open_via_plugin(window, url)
}

fn open_via_plugin<R: Runtime>(window: &WebviewWindow<R>, url: &str) -> Result<(), OpenFailure> {
    use tauri_plugin_opener::OpenerExt;

    window
        .opener()
        .open_url(url, None::<&str>)
        .map_err(|error| {
            tracing::warn!("opening a link failed: {error}");
            OpenFailure::Failed
        })
}

#[cfg(target_os = "linux")]
fn open_via_gtk<R: Runtime>(window: &WebviewWindow<R>, url: &str) -> Result<(), String> {
    use gtk::prelude::WidgetExt;

    let gtk_window = window.gtk_window().map_err(|error| error.to_string())?;
    let context = gtk_window
        .display()
        .app_launch_context()
        .ok_or_else(|| "the display has no launch context".to_owned())?;
    context.set_timestamp(gtk::current_event_time());
    gio::AppInfo::launch_default_for_uri(url, Some(&context)).map_err(|error| error.to_string())
}
