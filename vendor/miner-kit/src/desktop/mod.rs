// ! The parts of the miners' desktop apps that depend on no miner (feature
// `tauri`).

pub mod autostart;
pub mod local_api_server;
pub mod open_url;
pub mod remote_access;
pub mod tray;
pub mod updates;

use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Manager, Runtime};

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

pub fn miner_stopped<S: DesktopState, R: Runtime>(app: &AppHandle<R>) -> bool {
    app.try_state::<S>()
        .is_some_and(|state| state.stopped().load(Ordering::SeqCst))
}

pub async fn quit<S: DesktopState, R: Runtime>(app: AppHandle<R>) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }

    stop_miner::<S, R>(&app).await;
    app.exit(0);
}
