pub mod account;
pub mod api;
pub mod catalog;
pub mod config;
pub mod domain;
pub(crate) mod drops_api;
pub mod error;
pub mod events;
pub mod i18n;
pub mod kick;
pub mod links;
pub mod logins;
pub mod logs;
pub mod miner;
pub mod notifications;
pub mod requests;
pub mod scheduler;
pub mod store;
pub mod updates;

pub use error::{Error, Result};
pub use miner::manager::{AuthenticatedToken, KickLoginEntrance, Manager};

pub const APP_NAME: &str = "Kick Miner";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const REPOSITORY_URL: &str = env!("CARGO_PKG_REPOSITORY");

// ! The version every branch declares: `.github/bump-version.py` writes the
// real one into the release tag's commit only, and refuses to release this
// one. Never a real release number: a release carrying it would open the
// `-dev` data folder (`release_build`) and rank above every later release
// (`store::version_rank`).
pub const UNRELEASED_VERSION: &str = "0.0.0";

const DEV_FOLDER_SUFFIX: &str = "-dev";

// ! The one rule for the default data folder: only a release build (release
// mode and the version of a release tag) opens the real one. A debug build or
// a build of `main` opens its own, so it never rewrites the installed app's
// data in a format that app cannot read. `DATA_DIR` still overrides both.
pub fn release_build() -> bool {
    !cfg!(debug_assertions) && VERSION != UNRELEASED_VERSION
}

pub fn data_folder_name(name: &str, release: bool) -> String {
    if release {
        name.to_owned()
    } else {
        format!("{name}{DEV_FOLDER_SUFFIX}")
    }
}

// ! What the app tells the services it calls besides Kick (to Kick it looks
// like a browser): its version, the kind of install and the system.
pub fn user_agent(install_kind: api::InstallKind) -> String {
    miner_kit::install::user_agent("KickMiner", VERSION, install_kind, REPOSITORY_URL)
}

pub fn app(install_kind: api::InstallKind) -> miner_kit::App {
    miner_kit::App {
        name: APP_NAME,
        version: VERSION,
        repository_url: REPOSITORY_URL,
        user_agent: user_agent(install_kind),
    }
}
