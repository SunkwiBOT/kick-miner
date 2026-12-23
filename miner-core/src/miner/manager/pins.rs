use std::collections::BTreeMap;

use serde::de::DeserializeOwned;

use super::*;
use crate::api::PinnedRulesView;
use crate::config::{FarmRowKind, NoticeKey};
use crate::scheduler::QueueReason;

// ! By account, the rows « Only my pinned campaigns » switched off, for the day it is left.
const SET_ASIDE_KEY: &str = "farm_rows_set_aside";
// ! By account, what a pin meant before it farmed a campaign whose row is off: written once, by the
// first start of a version that does.
const BEFORE_KEY: &str = "farm_before_pinned_rules";

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) struct BeforePinnedRules {
    narrowed: bool,
    pinned: Vec<String>,
}

impl BeforePinnedRules {
    pub(super) fn told_to(&self, account: &AccountSnapshot) -> Option<PinnedRulesView> {
        let settings = &account.settings;

        if settings.dismissed_notices.contains(&NoticeKey::PinnedRules) {
            return None;
        }

        let narrowed = self.narrowed && settings.farm.narrowed_by_pins();
        let farmed = account
            .queue
            .iter()
            .filter(|item| {
                item.reason == QueueReason::Pinned && self.pinned.contains(&item.campaign_id)
            })
            .count() as u32;

        (narrowed || farmed > 0).then_some(PinnedRulesView { narrowed, farmed })
    }
}

fn read<T: DeserializeOwned + Default>(store: &Store, key: &str) -> Result<T> {
    Ok(store
        .get_setting(key)?
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default())
}

fn write<T: serde::Serialize>(store: &Store, key: &str, value: &T) -> Result<()> {
    let text = serde_json::to_string(value).map_err(|error| Error::Storage(error.to_string()))?;

    store.set_setting(key, &text)
}

// ! `ran_before`: another version ran on this data folder. A new one has nothing to be told.
pub(super) fn note_before(store: &Store, ran_before: bool) -> Result<()> {
    if store.get_setting(BEFORE_KEY)?.is_some() {
        return Ok(());
    }

    let mut before = BTreeMap::new();

    if ran_before {
        for record in store.accounts()? {
            let farm = record.settings.farm;
            let narrowed = farm.narrowed_by_pins();

            if narrowed || !farm.pinned_campaign_ids.is_empty() {
                let pinned = farm.pinned_campaign_ids;

                before.insert(record.id, BeforePinnedRules { narrowed, pinned });
            }
        }
    }

    write(store, BEFORE_KEY, &before)
}

impl Manager {
    pub(super) fn pinned_rules(&self) -> BTreeMap<String, BeforePinnedRules> {
        read(&self.store, BEFORE_KEY).unwrap_or_else(|error| {
            tracing::warn!(%error, "what pins farmed before the update could not be read");

            BTreeMap::new()
        })
    }

    pub(super) fn rows_set_aside(&self) -> BTreeMap<String, Vec<FarmRowKind>> {
        read(&self.store, SET_ASIDE_KEY).unwrap_or_else(|error| {
            tracing::warn!(%error, "the rows switched off by the pins could not be read");

            BTreeMap::new()
        })
    }

    // ! Under `account_settings`' lock, before the settings themselves are saved.
    pub(super) fn follow_pinned_only(
        &self,
        account_id: &str,
        before: &AccountSettings,
        settings: &mut AccountSettings,
    ) -> Result<()> {
        let mut kept: BTreeMap<String, Vec<FarmRowKind>> = read(&self.store, SET_ASIDE_KEY)?;
        let known = kept.remove(account_id).unwrap_or_default();
        let mut set_aside = known.clone();

        settings
            .farm
            .follow_pinned_only(&before.farm, &mut set_aside);

        if set_aside == known {
            return Ok(());
        }

        if !set_aside.is_empty() {
            kept.insert(account_id.to_owned(), set_aside);
        }

        write(&self.store, SET_ASIDE_KEY, &kept)
    }

    pub(super) fn forget_pins(&self, account_id: &str) {
        let forgotten = read::<BTreeMap<String, Vec<FarmRowKind>>>(&self.store, SET_ASIDE_KEY)
            .and_then(|mut kept| match kept.remove(account_id) {
                Some(_) => write(&self.store, SET_ASIDE_KEY, &kept),
                None => Ok(()),
            });

        if let Err(error) = forgotten {
            tracing::warn!(%error, "the removed account's rows could not be forgotten");
        }
    }
}
