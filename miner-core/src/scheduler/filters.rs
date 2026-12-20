use super::*;

use jiff::Timestamp;

use crate::config::{
    AccountSettings, CategoryEntry, ExclusionList, ExclusionSide, FarmRow, FarmRowKind, IgnoredKind,
};
use crate::domain::{BenefitKind, Campaign, Category, Channel, LinkStanding, TimedDrop};

pub(super) fn contains_ci(haystack: &str, needle: &str) -> bool {
    haystack.to_lowercase().contains(&needle.to_lowercase())
}

// ! `word` (trimmed, any case) standing alone in `text`: no letter or digit
// right before or after it. An edge of the word that is not a letter or a
// digit ("#ad") needs no boundary on that side.
pub fn whole_word(text: &str, word: &str) -> bool {
    let word = word.trim().to_lowercase();

    if word.is_empty() {
        return false;
    }

    let text = text.to_lowercase();
    let starts_alnum = word.chars().next().is_some_and(char::is_alphanumeric);
    let ends_alnum = word.chars().next_back().is_some_and(char::is_alphanumeric);

    text.match_indices(&word).any(|(at, found)| {
        let before = text[..at].chars().next_back();
        let after = text[at + found.len()..].chars().next();

        !(starts_alnum && before.is_some_and(char::is_alphanumeric))
            && !(ends_alnum && after.is_some_and(char::is_alphanumeric))
    })
}

fn same_name(category: &Category, name: &str) -> bool {
    let name = name.trim();

    if name.is_empty() {
        return false;
    }

    // ! A name without Latin letters or digits ("原神") has no slug: two empty
    // slugs would make every such category match.
    let slug = miner_kit::text::category_slug(name);

    category.name.eq_ignore_ascii_case(name)
        || category.id == name
        || (!slug.is_empty() && category.slug().eq_ignore_ascii_case(&slug))
}

// ! An id, carried from search, matches exactly and never falls back to the
// name match below: a category renamed on Kick keeps matching by id.
pub fn entry_matches(category: &Category, entry: &CategoryEntry) -> bool {
    match entry.id.as_deref().filter(|id| !id.is_empty()) {
        Some(id) => category.id == id,
        None => same_name(category, &entry.name),
    }
}

pub(super) fn category_entry_matches(campaign: &Campaign, entry: &CategoryEntry) -> bool {
    entry_matches(&campaign.category, entry)
}

fn names_contain(campaign: &Campaign, word: &str) -> bool {
    let word = word.trim();

    !word.is_empty()
        && (contains_ci(&campaign.name, word)
            || campaign.drops.iter().any(|d| contains_ci(&d.name, word)))
}

// ! The first exclusion keeping the campaign out of `side`: the campaign
// ignored, then its category, then a word of its names.
pub fn excluded_by(
    settings: &AccountSettings,
    campaign: &Campaign,
    side: ExclusionSide,
) -> Option<ExcludedBy> {
    let exclusions = &settings.exclusions;
    let by = |list| Some(ExcludedBy { list, side });

    if ignored_on(settings, campaign, side) {
        return by(ExclusionList::Ignored);
    }

    if exclusions
        .categories
        .iter()
        .any(|entry| entry.sides.covers(side) && category_entry_matches(campaign, &entry.category))
    {
        return by(ExclusionList::Category);
    }

    if exclusions
        .words
        .iter()
        .any(|entry| entry.sides.covers(side) && names_contain(campaign, &entry.word))
    {
        return by(ExclusionList::Word);
    }

    None
}

// ! A campaign is kept out when its Drops side is excluded, else when
// « Farm Drops » is off.
pub(super) fn exclusion(settings: &AccountSettings, campaign: &Campaign) -> Option<Refusal> {
    match excluded_by(settings, campaign, ExclusionSide::Drops) {
        Some(by) if by.list == ExclusionList::Ignored => Some(Refusal {
            reason: LeftOutReason::Ignored,
            excluded_by: Some(by),
        }),
        Some(by) => Some(Refusal {
            reason: LeftOutReason::Filtered,
            excluded_by: Some(by),
        }),
        None if !settings.farm.masters.drops => Some(LeftOutReason::MasterOff.into()),
        None => None,
    }
}

pub fn excluded(settings: &AccountSettings, campaign: &Campaign) -> bool {
    exclusion(settings, campaign).is_some()
}

// ! Whether the account claims this reward by itself: never one ignored on
// its own side (`ignored`, `AccountSettings::ignored_drop_ids`), nor one of a
// campaign kept out of the Drops side (its master off or an exclusion
// covering it). Such a reward stays claimable by hand.
pub fn auto_claims(
    settings: &AccountSettings,
    campaign: &Campaign,
    drop: &TimedDrop,
    ignored: &[String],
) -> bool {
    !ignored.contains(&drop.id) && !excluded(settings, campaign)
}

// ! The channel points side of a category or a word, on a stream: its
// category, else a whole word of its live title.
pub(super) fn stream_excluded<'a>(
    settings: &'a AccountSettings,
    channel: &Channel,
) -> Option<(ExclusionList, &'a str)> {
    let exclusions = &settings.exclusions;
    let side = ExclusionSide::ChannelPoints;

    if let Some(category) = &channel.category {
        if let Some(entry) = exclusions
            .categories
            .iter()
            .find(|entry| entry.sides.covers(side) && entry_matches(category, &entry.category))
        {
            return Some((ExclusionList::Category, entry.category.name.as_str()));
        }
    }

    let title = channel.title.as_deref()?;

    exclusions
        .words
        .iter()
        .find(|entry| entry.sides.covers(side) && whole_word(title, &entry.word))
        .map(|entry| (ExclusionList::Word, entry.word.as_str()))
}

// ! An ignored entry keeping the campaign out of `side`: the campaign
// itself, or one of its Drops on its other side
// (`IgnoredEntry::covers_campaign`).
pub(super) fn ignored_on(
    settings: &AccountSettings,
    campaign: &Campaign,
    side: ExclusionSide,
) -> bool {
    settings
        .exclusions
        .ignored
        .iter()
        .any(|entry| match entry.kind {
            IgnoredKind::Campaign => entry.id == campaign.id && entry.sides.covers(side),
            IgnoredKind::Drop => {
                entry.covers_campaign(side)
                    && (entry.campaign_id.as_deref() == Some(campaign.id.as_str())
                        || campaign.drops.iter().any(|drop| drop.id == entry.id))
            }
        })
}

// ! Why no reward of the campaign can be watched now. A reward still earnable
// later waits; otherwise the most telling block of its open rewards wins.
pub(super) fn idle_reason(
    campaign: &Campaign,
    now: Timestamp,
    excluded: &[String],
) -> LeftOutReason {
    if campaign.finished(now, excluded) {
        return LeftOutReason::Finished;
    }

    let open: Vec<&TimedDrop> = campaign
        .drops
        .iter()
        .filter(|d| !d.complete() && d.ends_at > now)
        .collect();

    if open.iter().any(|d| d.earnable(now, excluded)) {
        return LeftOutReason::Waiting;
    }

    if open.is_empty() {
        LeftOutReason::NotActive
    } else {
        LeftOutReason::Ignored
    }
}

pub(super) fn priority_index(settings: &AccountSettings, campaign: &Campaign) -> Option<usize> {
    settings
        .farm
        .priority_categories
        .iter()
        .position(|entry| category_entry_matches(campaign, entry))
}

// ! What one row says of a campaign: `None` when the row is not meant for
// it, its place within the row when it takes it, the reason when it is meant
// for it but refuses it.
pub(super) fn row_fit(
    input: &FarmInput<'_>,
    campaign: &Campaign,
    now: Timestamp,
    row: &FarmRow,
) -> Option<Result<i64, LeftOutReason>> {
    let settings = input.settings;
    let pinned = |place: i64| {
        if row.pinned_only && !settings.farm.pinned(&campaign.id) {
            Err(LeftOutReason::NotPinned)
        } else {
            Ok(place)
        }
    };
    let next_gives = |kind: BenefitKind| {
        campaign
            .next_drop(now, &input.ignored, &input.priority)
            .is_some_and(|drop| drop.benefits.iter().any(|b| b.kind == Some(kind)))
    };

    match row.kind {
        FarmRowKind::PriorityCategories => {
            priority_index(settings, campaign).map(|index| Ok(index as i64))
        }
        FarmRowKind::InGameItems => next_gives(BenefitKind::InGameItem).then_some(Ok(0)),
        FarmRowKind::Emotes => next_gives(BenefitKind::Emote).then_some(Ok(0)),
        FarmRowKind::Linked => {
            (campaign.link_standing() != LinkStanding::NotLinked).then(|| pinned(0))
        }
        FarmRowKind::Unlinked => {
            (campaign.link_standing() == LinkStanding::NotLinked).then(|| pinned(0))
        }
    }
}

// ! « Unlinked categories » is a filter, not only a row: off, or on with « Only my pinned
// campaigns » for a campaign not pinned, a campaign whose publisher account is not linked is not
// farmed, whatever other row would take it, unless it is placed by hand.
fn unlinked_refusal(settings: &AccountSettings, campaign: &Campaign) -> Option<LeftOutReason> {
    if campaign.link_standing() != LinkStanding::NotLinked
        || settings.farm.campaign_order.contains(&campaign.id)
    {
        return None;
    }

    let row = settings.farm.row(FarmRowKind::Unlinked)?;

    if !row.enabled {
        Some(LeftOutReason::NotLinked)
    } else if row.pinned_only && !settings.farm.pinned(&campaign.id) {
        Some(LeftOutReason::NotPinned)
    } else {
        None
    }
}

// ! The refusal of `unlinked_refusal` keeps out; else the first enabled row taking the
// campaign, with its position and the campaign's place within it; else the refusal of the first
// enabled row meant for it, or `RowOff`.
pub fn row_of(
    input: &FarmInput<'_>,
    campaign: &Campaign,
    now: Timestamp,
) -> Result<(FarmRowKind, usize, i64), LeftOutReason> {
    if let Some(refusal) = unlinked_refusal(input.settings, campaign) {
        return Err(refusal);
    }

    let mut refusal = None;

    for (position, row) in input.settings.farm.rows.iter().enumerate() {
        if !row.enabled {
            continue;
        }

        match row_fit(input, campaign, now, row) {
            Some(Ok(place)) => return Ok((row.kind, position, place)),
            Some(Err(reason)) => {
                refusal.get_or_insert(reason);
            }
            None => {}
        }
    }

    Err(refusal.unwrap_or(LeftOutReason::RowOff))
}
