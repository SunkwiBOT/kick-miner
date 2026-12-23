pub mod account;
pub mod clock;
#[cfg(feature = "tauri")]
pub mod desktop;
pub mod feed;
pub mod follow_sync;
pub mod fs;
pub mod http;
pub mod ids;
pub mod install;
pub mod interface_scale;
pub mod local_api;
pub mod logs;
pub mod nickname;
pub mod notifications;
pub mod pace;
pub mod predictions;
pub mod ready_drops;
pub mod remote_access;
pub mod requests;
pub mod server;
pub mod settings_key;
pub mod snapshot_patch;
pub mod sql;
pub mod store;
pub mod sync;
pub mod text;
pub mod tz;
pub mod updates;
pub mod upgrade;
pub mod vault;
pub mod view_state;
pub mod whats_new;

mod app;
mod secret;

pub use app::App;
pub use secret::Secret;
