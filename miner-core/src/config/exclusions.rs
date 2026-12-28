use super::*;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::error::{Error, Result};

// ! The two things an exclusion can keep out, in any combination: Kick has no badges side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum ExclusionSide {
    Drops,
    ChannelPoints,
}

impl ExclusionSide {
    pub const ALL: [Self; 2] = [Self::Drops, Self::ChannelPoints];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(default)]
#[ts(rename = "ExclusionSidesType")]
pub struct ExclusionSides {
    pub drops: bool,
    pub channel_points: bool,
}

impl ExclusionSides {
    pub const fn covers(&self, side: ExclusionSide) -> bool {
        match side {
            ExclusionSide::Drops => self.drops,
            ExclusionSide::ChannelPoints => self.channel_points,
        }
    }

    pub const fn any(&self) -> bool {
        self.drops || self.channel_points
    }

    // ! Adding an entry that is already listed turns on the new sides only.
    pub fn merge(&mut self, other: Self) {
        self.drops |= other.drops;
        self.channel_points |= other.channel_points;
    }
}

// ! The list an exclusion belongs to, as « Why? » names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum ExclusionList {
    Ignored,
    Category,
    Word,
    // ! On every side: the channel is never watched.
    Channel,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "ExcludedCategoryType")]
pub struct ExcludedCategory {
    pub category: CategoryEntry,
    pub sides: ExclusionSides,
}

// ! Matched anywhere in a name, whatever the case, its edge spaces trimmed;
// on the channel points side, as a whole word of the live title.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "ExcludedWordType")]
pub struct ExcludedWord {
    pub word: String,
    pub sides: ExclusionSides,
}

// ! A channel never watched, for anything. Its id is its address, what stays when its name changes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "ExcludedChannelType")]
pub struct ExcludedChannel {
    pub id: String,
    pub login: String,
    pub display_name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum IgnoredKind {
    Campaign,
    Drop,
}

// ! A campaign or one of its Drops, kept with the name and
// category it had when it was ignored: one that left the catalogue still
// shows them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "IgnoredEntryType")]
pub struct IgnoredEntry {
    pub kind: IgnoredKind,
    // ! The campaign id for `CAMPAIGN`, the Drop id for `DROP`.
    pub id: String,
    // ! The campaign a Drop belongs to, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub campaign_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub category: Option<CategoryEntry>,
    pub sides: ExclusionSides,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(default)]
#[ts(rename = "ExclusionsType")]
pub struct Exclusions {
    pub ignored: Vec<IgnoredEntry>,
    pub categories: Vec<ExcludedCategory>,
    pub words: Vec<ExcludedWord>,
    pub channels: Vec<ExcludedChannel>,
}

pub fn same_word(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

impl IgnoredKind {
    // ! The side that stops the ignored reward itself: never followed nor
    // claimed. Its other side acts on the rest of its campaign.
    pub const fn own_side(self) -> Option<ExclusionSide> {
        match self {
            Self::Campaign => None,
            Self::Drop => Some(ExclusionSide::Drops),
        }
    }
}

impl IgnoredEntry {
    // ! Whether this Drop entry keeps the rest of its campaign out of `side`:
    // its channel points side covers the whole campaign.
    pub fn covers_campaign(&self, side: ExclusionSide) -> bool {
        self.kind != IgnoredKind::Campaign
            && self.kind.own_side() != Some(side)
            && self.sides.covers(side)
    }
}

impl Exclusions {
    // ! The Drops ignored on their own side.
    pub fn ignored_drop_ids(&self) -> Vec<String> {
        self.ignored
            .iter()
            .filter(|entry| {
                entry
                    .kind
                    .own_side()
                    .is_some_and(|side| entry.sides.covers(side))
            })
            .map(|entry| entry.id.clone())
            .collect()
    }

    pub fn ignored_campaign(&self, campaign_id: &str) -> Option<&IgnoredEntry> {
        self.ignored
            .iter()
            .find(|entry| entry.kind == IgnoredKind::Campaign && entry.id == campaign_id)
    }

    pub fn excludes_channel(&self, id: &str) -> bool {
        self.channels.iter().any(|channel| channel.id == id)
    }

    // ! Each entry once: a later duplicate only adds its sides to the first.
    pub fn add_category(&mut self, entry: ExcludedCategory) {
        match self
            .categories
            .iter_mut()
            .find(|known| known.category.same_category(&entry.category))
        {
            Some(known) => known.sides.merge(entry.sides),
            None => self.categories.push(entry),
        }
    }

    pub fn add_word(&mut self, entry: ExcludedWord) {
        match self
            .words
            .iter_mut()
            .find(|known| same_word(&known.word, &entry.word))
        {
            Some(known) => known.sides.merge(entry.sides),
            None => self.words.push(entry),
        }
    }

    pub fn add_ignored(&mut self, entry: IgnoredEntry) {
        match self
            .ignored
            .iter_mut()
            .find(|known| known.kind == entry.kind && known.id == entry.id)
        {
            Some(known) => known.sides.merge(entry.sides),
            None => self.ignored.push(entry),
        }
    }

    pub(super) fn validate(&self) -> Result<()> {
        if self.ignored.len() > LIST_MAX {
            return invalid("exclusions.ignored");
        }

        if self.categories.len() > LIST_MAX {
            return invalid("exclusions.categories");
        }

        if self.words.len() > LIST_MAX {
            return invalid("exclusions.words");
        }

        if self.channels.len() > LIST_MAX {
            return invalid("exclusions.channels");
        }

        let no_side = || {
            Err(Error::InvalidRequest(
                "an exclusion covers at least one side".into(),
            ))
        };
        let duplicate = |list: &str| {
            Err(Error::InvalidRequest(format!(
                "exclusions.{list} holds each entry once"
            )))
        };

        for (index, entry) in self.ignored.iter().enumerate() {
            if !entry.sides.any() {
                return no_side();
            }

            short("exclusions.ignored.id", &entry.id)?;

            for text in [&entry.campaign_id, &entry.name].into_iter().flatten() {
                short("exclusions.ignored", text)?;
            }

            if let Some(category) = &entry.category {
                short_category_entry("exclusions.ignored.category", category)?;
            }

            if self.ignored[..index]
                .iter()
                .any(|other| other.kind == entry.kind && other.id == entry.id)
            {
                return duplicate("ignored");
            }
        }

        for (index, entry) in self.categories.iter().enumerate() {
            if !entry.sides.any() {
                return no_side();
            }

            short_category_entry("exclusions.categories", &entry.category)?;

            if self.categories[..index]
                .iter()
                .any(|other| other.category.same_category(&entry.category))
            {
                return duplicate("categories");
            }
        }

        for (index, entry) in self.words.iter().enumerate() {
            if !entry.sides.any() {
                return no_side();
            }

            if entry.word.trim().is_empty() {
                return invalid("exclusions.words");
            }

            short("exclusions.words", &entry.word)?;

            if self.words[..index]
                .iter()
                .any(|other| same_word(&other.word, &entry.word))
            {
                return duplicate("words");
            }
        }

        for (index, entry) in self.channels.iter().enumerate() {
            if entry.id.trim().is_empty() || entry.login.trim().is_empty() {
                return invalid("exclusions.channels");
            }

            for text in [&entry.id, &entry.login, &entry.display_name] {
                short("exclusions.channels", text)?;
            }

            if self.channels[..index]
                .iter()
                .any(|other| other.id == entry.id)
            {
                return duplicate("channels");
            }
        }

        Ok(())
    }
}
