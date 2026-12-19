mod notes;
mod releases;
mod schedule;

pub use notes::{releases_api_url, ReleaseNotes};
pub use releases::{Releases, Unreachable, UpdateHost};
pub use schedule::{on_schedule, UpdateSchedule};

use serde::{Deserialize, Serialize};

// ! Under the repository: the file the desktop updater reads too.
pub const LATEST_RELEASE_PATH: &str = "/releases/latest/download/latest.json";

pub fn latest_release_url(repository_url: &str) -> String {
    format!("{repository_url}{LATEST_RELEASE_PATH}")
}

// ! A release's own page, with its notes: its tag is the version after `v`.
pub fn release_page(repository_url: &str, version: &str) -> String {
    format!("{repository_url}/releases/tag/v{version}")
}

// ! What a found version means for the person told about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateAnnouncement {
    New,
    // ! Found again at the first check since the app started: a reminder on the
    // desktop only, the journal and the other channels told it already.
    Reminder,
    Known,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "VersionNotesType"))]
pub struct VersionNotes {
    pub version: String,
    pub notes: String,
}

impl VersionNotes {
    pub fn new(version: &str, notes: Option<&str>) -> Option<Self> {
        notes
            .map(str::trim)
            .filter(|notes| !notes.is_empty())
            .map(|notes| Self {
                version: version.to_owned(),
                notes: notes.to_owned(),
            })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "AvailableUpdateType"))]
pub struct AvailableUpdate {
    pub version: String,
    // ! Every version from the installed one (excluded) up to this one, newest first.
    pub notes: Vec<VersionNotes>,
}

impl AvailableUpdate {
    // ! Only this version's notes, from its release's `latest.json`.
    pub fn new(version: String, notes: Option<&str>) -> Self {
        let notes = VersionNotes::new(&version, notes).into_iter().collect();

        Self { version, notes }
    }
}
