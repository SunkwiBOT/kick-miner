// ! The « What's new » window, shown once after an update: the version the user ran before,
// kept until the window is seen. The dashboard lists the app's bundled notes after it.

use std::sync::Mutex;

use semver::Version;

use crate::store::{Settings, StoreError};
use crate::sync::locked;

pub const SEEN_KEY: &str = "whats_new_seen";

pub struct WhatsNew {
    current: String,
    since: Mutex<Option<String>>,
}

fn parse(version: &str) -> Option<Version> {
    Version::parse(version.trim().trim_start_matches('v')).ok()
}

impl WhatsNew {
    // ! `last_run`: the version the app ran before this start, read before the app records its own,
    // so a copy updated from a version older than this window still lists what changed since then.
    // Neither known is a fresh install: it only records the version. A downgrade keeps the newer
    // version seen, so going back up never lists notes already read.
    pub fn open(
        settings: &impl Settings,
        current: &str,
        last_run: Option<&str>,
    ) -> Result<Self, StoreError> {
        let seen = settings.setting(SEEN_KEY)?;
        let before = seen.as_deref().or(last_run).and_then(parse);
        let now = parse(current);
        let since = match (&before, &now) {
            (Some(before), Some(now)) if now > before => Some(before.to_string()),
            _ => None,
        };
        let downgrade = matches!((&before, &now), (Some(before), Some(now)) if now < before);

        if since.is_none() && !(downgrade && seen.is_some()) && seen.as_deref() != Some(current) {
            settings.set_setting(SEEN_KEY, current)?;
        }

        Ok(Self {
            current: current.to_owned(),
            since: Mutex::new(since),
        })
    }

    // ! The version the notes start after, while the window is still due.
    pub fn since(&self) -> Option<String> {
        locked(&self.since).clone()
    }

    // ! Says whether the window was still due, for the app to send its new state.
    pub fn seen(&self, settings: &impl Settings) -> Result<bool, StoreError> {
        let mut since = locked(&self.since);

        if since.is_none() {
            return Ok(false);
        }

        settings.set_setting(SEEN_KEY, &self.current)?;
        *since = None;

        Ok(true)
    }
}
