use miner_core::i18n;
use miner_kit::desktop::tray::Tray;
use tauri::{AppHandle, Wry};

pub use miner_kit::desktop::tray::TrayView;

pub const TRAY: Tray<Wry> = Tray {
    id: "kick-miner-tray",
    app_name: miner_core::APP_NAME,
    text,
    open: crate::show_main_window,
    quit,
};

fn text(language: &str, key: &str) -> String {
    i18n::text(language, key, &[])
}

fn quit(app: &AppHandle) {
    tauri::async_runtime::spawn(miner_kit::desktop::quit::<crate::AppState, _>(app.clone()));
}
