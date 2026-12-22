// ! The name this installation shows under on its product site (« My miners »). Its default is
// built by the API from the install kind and the system alone, never from the machine. A rename
// in the app rides on the next live status until the API acknowledges it; a rename on the site
// comes back in the answer to the next report. The last change wins.

use std::sync::{Arc, Mutex};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use super::stats::utf16_prefix;
use crate::store::{Settings, StoreError};
use crate::sync::locked;

pub const MAX_NAME_LENGTH: usize = 40;

const NAME_KEY: &str = "miner_name";
const CHANGED_AT_KEY: &str = "miner_name_changed_at";
const PENDING_KEY: &str = "miner_name_pending";
const DEFAULT_NAME_KEY: &str = "miner_default_name";
const PENDING: &str = "1";

#[derive(Debug, thiserror::Error)]
pub enum NameError {
    #[error("the name is longer than {MAX_NAME_LENGTH} characters")]
    TooLong,
    #[error("the name holds a control character")]
    ControlCharacter,
    #[error("the name could not be saved")]
    Store(#[source] StoreError),
}

// ! `name` is the user's own, `None` for the default; `default_name` is the API's, from the last
// answer, `None` before the first one. `max_length` is `MAX_NAME_LENGTH`, in UTF-16 units.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "MinerNameViewType"))]
pub struct MinerNameView {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub default_name: Option<String>,
    pub max_length: usize,
}

impl Default for MinerNameView {
    fn default() -> Self {
        Self {
            name: None,
            default_name: None,
            max_length: MAX_NAME_LENGTH,
        }
    }
}

// ! A rename made in the app that the API has not acknowledged yet: `value` `None` goes back to
// the default name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameChange {
    pub value: Option<String>,
    pub changed_at: Timestamp,
}

// ! The name the API answers a report with: its own default, the user's name (`None`: never
// renamed, or reset) and when that last changed.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NameAnswer {
    #[serde(default)]
    pub default_name: Option<String>,
    #[serde(default)]
    pub custom_name: Option<String>,
    #[serde(default)]
    pub name_changed_at: Option<Timestamp>,
}

// ! Trimmed; empty is the default name.
pub fn normalized(value: Option<&str>) -> Result<Option<String>, NameError> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };

    if value.chars().any(char::is_control) {
        return Err(NameError::ControlCharacter);
    }

    if utf16_prefix(value, MAX_NAME_LENGTH).len() < value.len() {
        return Err(NameError::TooLong);
    }

    Ok(Some(value.to_owned()))
}

#[derive(Clone)]
pub struct MinerName {
    store: Arc<dyn Settings>,
    // ! A rename and the adoption of an answer never interleave. Holds the view as last read,
    // `None` once either changed it.
    view: Arc<Mutex<Option<MinerNameView>>>,
}

impl MinerName {
    pub fn new(store: Arc<dyn Settings>) -> Self {
        Self {
            store,
            view: Arc::new(Mutex::new(None)),
        }
    }

    pub fn view(&self) -> MinerNameView {
        locked(&self.view)
            .get_or_insert_with(|| MinerNameView {
                name: self.read(NAME_KEY),
                default_name: self.read(DEFAULT_NAME_KEY),
                max_length: MAX_NAME_LENGTH,
            })
            .clone()
    }

    // ! `true` when the name changed: the live status should then leave early.
    pub fn set(&self, value: Option<&str>, now: Timestamp) -> Result<bool, NameError> {
        let value = normalized(value)?;
        let mut view = locked(&self.view);

        if value == self.read(NAME_KEY) {
            return Ok(false);
        }

        *view = None;
        self.write(NAME_KEY, value.as_deref())
            .and_then(|()| self.write(CHANGED_AT_KEY, Some(&now.to_string())))
            .and_then(|()| self.write(PENDING_KEY, Some(PENDING)))
            .map_err(NameError::Store)?;

        Ok(true)
    }

    pub fn pending(&self) -> Option<NameChange> {
        let _guard = locked(&self.view);

        self.read(PENDING_KEY)?;

        Some(NameChange {
            value: self.read(NAME_KEY),
            changed_at: self.read(CHANGED_AT_KEY)?.parse().ok()?,
        })
    }

    // ! After an answered report: the API's name becomes the app's, unless the user renamed it
    // again while that report was on its way (`sent` is the rename it carried); that newer
    // rename stays pending. `answer` is `None` when the answer could not be read: the rename
    // reached the API all the same.
    pub fn adopt(&self, sent: Option<&NameChange>, answer: Option<NameAnswer>) {
        let mut view = locked(&self.view);

        *view = None;

        let renamed_since = self.read(PENDING_KEY).is_some()
            && self.read(CHANGED_AT_KEY).and_then(|at| at.parse().ok())
                != sent.map(|change| change.changed_at);
        let written = match answer {
            Some(answer) if renamed_since => {
                self.write(DEFAULT_NAME_KEY, answer.default_name.as_deref())
            }
            Some(answer) => self
                .write(DEFAULT_NAME_KEY, answer.default_name.as_deref())
                .and_then(|()| self.write(NAME_KEY, answer.custom_name.as_deref()))
                .and_then(|()| {
                    self.write(
                        CHANGED_AT_KEY,
                        answer.name_changed_at.map(|at| at.to_string()).as_deref(),
                    )
                })
                .and_then(|()| self.write(PENDING_KEY, None)),
            None if renamed_since => Ok(()),
            None => self.write(PENDING_KEY, None),
        };

        if let Err(error) = written {
            tracing::warn!(%error, "the miner's name from the product API was not kept");
        }
    }

    fn read(&self, key: &str) -> Option<String> {
        self.store.setting(key).unwrap_or_else(|error| {
            tracing::warn!(%error, "the miner's name could not be read");

            None
        })
    }

    fn write(&self, key: &str, value: Option<&str>) -> Result<(), StoreError> {
        match value {
            Some(value) => self.store.set_setting(key, value),
            None => self.store.delete_setting(key),
        }
    }
}
