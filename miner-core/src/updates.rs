use std::time::Duration;

use miner_kit::updates::{AvailableUpdate, UpdateHost, UpdateSchedule};
use tokio::sync::Notify;

use crate::api::InstallKind;
use crate::requests::{RequestKind, RequestLog};
use crate::Manager;

pub type ReleaseNotes = miner_kit::updates::ReleaseNotes<RequestKind>;
pub type Releases = miner_kit::updates::Releases<RequestKind>;

// ! The same file as the `updater` endpoint of src-tauri/tauri.conf.json.
pub fn latest_release_url() -> String {
    miner_kit::updates::latest_release_url(crate::REPOSITORY_URL)
}

pub fn release_notes(install_kind: InstallKind) -> reqwest::Result<ReleaseNotes> {
    ReleaseNotes::new(&crate::app(install_kind), RequestKind::UpdateCheck)
}

pub fn releases(install_kind: InstallKind) -> reqwest::Result<Releases> {
    Releases::new(&crate::app(install_kind), RequestKind::UpdateCheck)
}

// ! Every version: a data folder a newer version wrote may need one past the latest release.
pub const RELEASES_PAGE: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/releases");

impl UpdateSchedule for Manager {
    fn changed(&self) -> &Notify {
        &self.changed
    }

    async fn interval(&self) -> Option<Duration> {
        self.global_settings().await.update_interval.period()
    }
}

impl UpdateHost<RequestKind> for Manager {
    fn requests(&self) -> &RequestLog {
        &self.requests
    }

    fn update_checked(&self) {
        Manager::update_checked(self);
    }

    fn announce_update(&self, update: &AvailableUpdate) {
        if let Err(error) = Manager::announce_update(self, update) {
            tracing::warn!(%error, "the new version was not announced");
        }
    }

    fn clear_update(&self) {
        Manager::clear_update(self);
    }
}
