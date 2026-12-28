use super::*;

use serde::{Deserialize, Deserializer, Serialize};
use ts_rs::TS;

use crate::domain::BenefitKind;
use crate::error::{Error, Result};

// ! A row of « What to farm, in order »: the first enabled row that
// takes a campaign decides its rank. Every kind is listed exactly once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum FarmRowKind {
    PriorityCategories,
    InGameItems,
    Emotes,
    Linked,
    Unlinked,
    Badges,
}

impl FarmRowKind {
    // ! A new account's rows, in their order (`FarmSettings::default`).
    pub const ALL: [Self; 6] = [
        Self::PriorityCategories,
        Self::InGameItems,
        Self::Emotes,
        Self::Linked,
        Self::Unlinked,
        Self::Badges,
    ];

    // ! The rows whose « Only my pinned campaigns » option exists.
    pub const fn pinnable(self) -> bool {
        matches!(self, Self::Linked | Self::Unlinked)
    }

    // ! The rows « Only my pinned campaigns » switches off when it is chosen: they take campaigns the
    // user did not pin.
    pub const fn set_aside_by_pins(self) -> bool {
        matches!(self, Self::PriorityCategories)
    }

    // ! The reward kind a row stands for, when it stands for one: their order
    // in the list picks a campaign's followed Drop, enabled or not.
    pub const fn benefit(self) -> Option<BenefitKind> {
        match self {
            Self::Badges => Some(BenefitKind::Badge),
            Self::InGameItems => Some(BenefitKind::InGameItem),
            Self::Emotes => Some(BenefitKind::Emote),
            Self::PriorityCategories | Self::Linked | Self::Unlinked => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "FarmRowType")]
pub struct FarmRow {
    pub kind: FarmRowKind,
    pub enabled: bool,
    // ! « Only my pinned campaigns »: the row takes only the pinned
    // campaigns. Always off on a row that is not `pinnable`.
    pub pinned_only: bool,
    // ! « Only my priority categories », on the unlinked row alone: the campaigns of the priority
    // categories pass, taken by that row at its place, and this one takes none of its own.
    // `pinned_only` goes first where both are sent.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub priority_only: bool,
}

impl FarmRow {
    pub const fn new(kind: FarmRowKind, enabled: bool) -> Self {
        Self {
            kind,
            enabled,
            pinned_only: false,
            priority_only: false,
        }
    }

    // ! A new account's row, on; the campaigns waiting for their publisher account to be linked are
    // farmed for its priority categories alone.
    pub const fn fresh(kind: FarmRowKind) -> Self {
        Self {
            priority_only: matches!(kind, FarmRowKind::Unlinked),
            ..Self::new(kind, true)
        }
    }

    pub const fn lets_priority_pass(&self) -> bool {
        self.enabled && self.priority_only && !self.pinned_only
    }

    // ! Its switch on, and campaigns of its own.
    pub const fn takes(&self) -> bool {
        self.enabled && !self.lets_priority_pass()
    }
}

// ! « Then, order by »: orders the campaigns a row takes with the same standing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum FarmSort {
    #[default]
    EndingSoonest,
    LowestRemaining,
}

// ! « Farm Drops »: above the rows and kept apart from them, so turning
// it off and on again changes no row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(rename = "FarmMastersType")]
pub struct FarmMasters {
    pub drops: bool,
}

impl Default for FarmMasters {
    fn default() -> Self {
        Self { drops: true }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(rename = "FarmSettingsType")]
pub struct FarmSettings {
    pub masters: FarmMasters,
    #[serde(deserialize_with = "complete_rows")]
    pub rows: Vec<FarmRow>,
    pub sort: FarmSort,
    // ! « Placed by hand »: campaign ids in the order the user dragged
    // them, ahead of every row.
    pub campaign_order: Vec<String>,
    pub pinned_campaign_ids: Vec<String>,
    // ! The « Priority categories » row, in its order.
    pub priority_categories: Vec<CategoryEntry>,
    pub skip_unfinishable: bool,
    // ! « Save a campaign about to be missed »: a lower campaign goes before one that still has the
    // time to finish after it. The rows and the campaigns placed by hand keep their order.
    pub rescue_ending: bool,
}

// ! Rows from before the « Badges » one existed take it last and off: on, even last, it would take
// the pinned campaigns no other row does.
fn with_badges_row(mut rows: Vec<FarmRow>) -> Vec<FarmRow> {
    if !rows.iter().any(|row| row.kind == FarmRowKind::Badges) {
        rows.push(FarmRow::new(FarmRowKind::Badges, false));
    }

    rows
}

pub(super) fn complete_rows<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<Vec<FarmRow>, D::Error> {
    Vec::deserialize(deserializer).map(with_badges_row)
}

pub fn default_farm_rows() -> Vec<FarmRow> {
    FarmRowKind::ALL.into_iter().map(FarmRow::fresh).collect()
}

impl Default for FarmSettings {
    fn default() -> Self {
        Self {
            masters: FarmMasters::default(),
            rows: default_farm_rows(),
            sort: FarmSort::default(),
            campaign_order: Vec::new(),
            pinned_campaign_ids: Vec::new(),
            priority_categories: Vec::new(),
            skip_unfinishable: true,
            rescue_ending: true,
        }
    }
}

impl FarmSettings {
    pub fn row(&self, kind: FarmRowKind) -> Option<&FarmRow> {
        self.rows.iter().find(|row| row.kind == kind)
    }

    pub fn pinned(&self, campaign_id: &str) -> bool {
        self.pinned_campaign_ids.iter().any(|id| id == campaign_id)
    }

    fn only_pinned(&self) -> bool {
        self.row(FarmRowKind::Linked)
            .is_some_and(|row| row.pinned_only)
    }

    // ! « Only my pinned campaigns » says true the moment it is chosen: the rows that take others go
    // off in the same save, kept in `set_aside`, and come back with « All these campaigns ». One the
    // user turned back on meanwhile is theirs again.
    pub fn follow_pinned_only(&mut self, before: &Self, set_aside: &mut Vec<FarmRowKind>) {
        match (before.only_pinned(), self.only_pinned()) {
            (false, true) => {
                set_aside.clear();

                for row in self
                    .rows
                    .iter_mut()
                    .filter(|row| row.kind.set_aside_by_pins())
                {
                    if row.enabled || before.row(row.kind).is_some_and(|row| row.enabled) {
                        set_aside.push(row.kind);
                    }

                    row.enabled = false;
                }
            }
            (true, true) => {
                set_aside.retain(|kind| self.row(*kind).is_some_and(|row| !row.enabled));
            }
            (true, false) => {
                for row in &mut self.rows {
                    row.enabled |= set_aside.contains(&row.kind);
                }

                set_aside.clear();
            }
            (false, false) => set_aside.clear(),
        }
    }

    // ! Farms less since a reward's row and the campaigns placed by hand follow « Only my pinned
    // campaigns » too.
    pub fn narrowed_by_pins(&self) -> bool {
        let on = |kind| self.row(kind).is_some_and(|row| row.enabled);
        let only = |kind| self.row(kind).is_some_and(|row| row.pinned_only);

        (only(FarmRowKind::Linked) || only(FarmRowKind::Unlinked))
            && (on(FarmRowKind::InGameItems)
                || on(FarmRowKind::Emotes)
                || self.campaign_order.iter().any(|id| !self.pinned(id)))
    }

    // ! The reward kinds in the order their rows are listed, then every other
    // kind. Within a campaign, Kick credits every reward's watch time at
    // once: this picks the Drop a campaign is followed by among those needing
    // the same minutes left, and breaks the last ties between campaigns.
    pub fn reward_priority(&self) -> Vec<BenefitKind> {
        let mut kinds: Vec<BenefitKind> = self
            .rows
            .iter()
            .filter_map(|row| row.kind.benefit())
            .collect();

        for kind in BenefitKind::ALL {
            if !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }

        kinds
    }

    pub(super) fn validate(&self) -> Result<()> {
        if self.rows.len() != FarmRowKind::ALL.len()
            || FarmRowKind::ALL
                .iter()
                .any(|kind| !self.rows.iter().any(|row| row.kind == *kind))
        {
            return Err(Error::InvalidRequest(
                "farm.rows must hold each row once".into(),
            ));
        }

        if self
            .rows
            .iter()
            .any(|row| row.pinned_only && !row.kind.pinnable())
        {
            return invalid("farm.rows.pinned_only");
        }

        if self
            .rows
            .iter()
            .any(|row| row.priority_only && row.kind != FarmRowKind::Unlinked)
        {
            return invalid("farm.rows.priority_only");
        }

        for (name, list) in [
            ("farm.campaign_order", &self.campaign_order),
            ("farm.pinned_campaign_ids", &self.pinned_campaign_ids),
        ] {
            if list.len() > LIST_MAX {
                return invalid(name);
            }

            list.iter().try_for_each(|entry| short(name, entry))?;
        }

        if self.priority_categories.len() > LIST_MAX {
            return invalid("farm.priority_categories");
        }

        self.priority_categories
            .iter()
            .try_for_each(|entry| short_category_entry("farm.priority_categories", entry))
    }
}
