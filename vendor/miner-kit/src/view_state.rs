// ! How the dashboard's pages were left (a page's tabs, view, sort, filters, the section of a
// settings page), kept once per installation in the app's own store: every browser and computer
// opening the same app finds them as the last one left them. A view is named by the dashboard
// (a page, or a page and an account) and holds each of its address parameters with its values;
// free-text search never comes here.

use std::collections::BTreeMap;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::store::{Settings, StoreError};
use crate::sync::locked;

pub const VIEW_STATE_KEY: &str = "view_state";

// ! Far above what the dashboard writes (a page per view, an account's own beside it), low enough
// that a caller cannot grow the store without end.
pub const MAX_VIEWS: usize = 512;
pub const MAX_PARAMS: usize = 24;
pub const MAX_VALUES: usize = 128;
pub const MAX_NAME_CHARS: usize = 96;
pub const MAX_VALUE_CHARS: usize = 160;

pub type View = BTreeMap<String, Vec<String>>;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "ViewStateType"))]
pub struct ViewState {
    pub views: BTreeMap<String, View>,
}

// ! Each view named here is replaced whole, `null` forgets it; the views not named stay.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "ViewStateUpdateType"))]
pub struct ViewStateUpdate {
    pub views: BTreeMap<String, Option<View>>,
}

#[derive(Debug, thiserror::Error)]
pub enum ViewStateError {
    #[error("a view, a parameter or a value is empty, too long or too many")]
    Invalid,
    #[error("the view state could not be read or written: {0}")]
    Store(StoreError),
}

fn name_fits(name: &str) -> bool {
    !name.is_empty() && name.chars().count() <= MAX_NAME_CHARS
}

fn view_fits(view: &View) -> bool {
    view.len() <= MAX_PARAMS
        && view.iter().all(|(param, values)| {
            name_fits(param)
                && values.len() <= MAX_VALUES
                && values
                    .iter()
                    .all(|value| value.chars().count() <= MAX_VALUE_CHARS)
        })
}

// ! What a stored blob still says: a view whose shape no longer reads (an older or newer
// version's, a hand edit) is left out, and any other key is ignored, never the whole state lost.
fn read_stored(raw: &str) -> ViewState {
    let Ok(Value::Object(mut stored)) = serde_json::from_str::<Value>(raw) else {
        return ViewState::default();
    };
    let Some(Value::Object(views)) = stored.remove("views") else {
        return ViewState::default();
    };

    ViewState {
        views: views
            .into_iter()
            .filter(|(name, _)| name_fits(name))
            .filter_map(|(name, view)| {
                serde_json::from_value::<View>(view)
                    .ok()
                    .filter(view_fits)
                    .map(|view| (name, view))
            })
            .take(MAX_VIEWS)
            .collect(),
    }
}

// ! One read-change-write at a time: two dashboards saving different views at once both land.
#[derive(Default)]
pub struct ViewStates {
    write: Mutex<()>,
}

impl ViewStates {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn read(&self, settings: &impl Settings) -> Result<ViewState, StoreError> {
        Ok(settings
            .setting(VIEW_STATE_KEY)?
            .map(|raw| read_stored(&raw))
            .unwrap_or_default())
    }

    pub fn update(
        &self,
        settings: &impl Settings,
        update: ViewStateUpdate,
    ) -> Result<(), ViewStateError> {
        let fits = update.views.len() <= MAX_VIEWS
            && update
                .views
                .iter()
                .all(|(name, view)| name_fits(name) && view.as_ref().is_none_or(view_fits));

        if !fits {
            return Err(ViewStateError::Invalid);
        }

        let _write = locked(&self.write);
        let mut state = self.read(settings).map_err(ViewStateError::Store)?;

        for (name, view) in update.views {
            match view {
                Some(view) if !view.is_empty() => {
                    state.views.insert(name, view);
                }
                _ => {
                    state.views.remove(&name);
                }
            }
        }

        if state.views.len() > MAX_VIEWS {
            return Err(ViewStateError::Invalid);
        }

        write(settings, &state).map_err(ViewStateError::Store)
    }

    // ! The dashboard names an account's own views `<page>/<account id>`: they go with the account,
    // never left to fill the store.
    pub fn forget_account(
        &self,
        settings: &impl Settings,
        account_id: &str,
    ) -> Result<(), StoreError> {
        let _write = locked(&self.write);
        let mut state = self.read(settings)?;
        let before = state.views.len();

        state
            .views
            .retain(|name, _| name.split_once('/').is_none_or(|(_, id)| id != account_id));

        if state.views.len() == before {
            return Ok(());
        }

        write(settings, &state)
    }
}

fn write(settings: &impl Settings, state: &ViewState) -> Result<(), StoreError> {
    let raw = serde_json::to_string(state).map_err(|error| -> StoreError { Box::new(error) })?;

    settings.set_setting(VIEW_STATE_KEY, &raw)
}
