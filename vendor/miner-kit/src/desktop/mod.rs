// ! The parts of the miners' desktop apps that depend on no miner (feature
// `tauri`).

pub mod autostart;
pub mod local_api_server;
pub mod open_url;
pub mod remote_access;
pub mod tray;
pub mod updates;
pub mod window_place;

use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Manager, Runtime, WebviewWindow};

// ! The app's state, managed by Tauri: what a quit, an update or a crash
// recovery stops.
pub trait DesktopState: Send + Sync + 'static {
    // ! Set once the miner was stopped: the core cannot start again in the
    // same process, so the flag lets a failed update restart the app.
    fn stopped(&self) -> &AtomicBool;

    // ! Everything that runs beside the miner (remote access: `cloudflared`,
    // the embedded server), then the miner itself.
    fn shut_down(&self) -> impl Future<Output = ()> + Send;
}

pub async fn stop_miner<S: DesktopState, R: Runtime>(app: &AppHandle<R>) {
    let Some(state) = app.try_state::<S>() else {
        return;
    };

    state.stopped().store(true, Ordering::SeqCst);
    state.shut_down().await;
}

// ! Called before the window first shows, so the page never flashes at another size; the
// dashboard sets it again on each change.
pub fn apply_interface_scale<R: Runtime>(window: &WebviewWindow<R>, percent: u16) {
    if let Err(error) = window.set_zoom(crate::interface_scale::zoom_factor(percent)) {
        tracing::warn!("the interface size could not be applied: {error}");
    }
}

pub fn miner_stopped<S: DesktopState, R: Runtime>(app: &AppHandle<R>) -> bool {
    app.try_state::<S>()
        .is_some_and(|state| state.stopped().load(Ordering::SeqCst))
}

pub async fn quit<S: DesktopState, R: Runtime>(app: AppHandle<R>) {
    if let Some(window) = app.get_webview_window("main") {
        window_place::save_before_hiding(&app, &window);
        let _ = window.hide();
    }

    stop_miner::<S, R>(&app).await;
    app.exit(0);
}
