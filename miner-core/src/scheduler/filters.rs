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
            excluded_by: Some(by),
            ..LeftOutReason::Ignored.into()
        }),
        Some(by) => Some(Refusal {
            excluded_by: Some(by),
            ..LeftOutReason::Filtered.into()
        }),
        None if !settings.farm.masters.drops => Some(LeftOutReason::MasterOff.into()),
        None => None,
    }
}

// ! A campaign only some channels stream, every one of them excluded: nothing can be watched for it.
pub(super) fn channels_excluded(
    settings: &AccountSettings,
    campaign: &Campaign,
) -> Option<Refusal> {
    let mut allowed = campaign.allowed_channels.iter().peekable();

    allowed.peek()?;

    allowed
        .all(|login| settings.exclusions.excludes_channel(login))
        .then(|| Refusal {
            excluded_by: Some(ExcludedBy {
                list: ExclusionList::Channel,
                side: ExclusionSide::Drops,
            }),
            ..LeftOutReason::Filtered.into()
        })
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

// ! The channel points side of an exclusion, on a stream: the channel itself, its
// category, else a whole word of its live title.
pub(super) fn stream_excluded<'a>(
    settings: &'a AccountSettings,
    channel: &'a Channel,
) -> Option<(ExclusionList, &'a str)> {
    let exclusions = &settings.exclusions;
    let side = ExclusionSide::ChannelPoints;

    if exclusions.excludes_channel(&channel.id) {
        return Some((ExclusionList::Channel, channel.login.as_str()));
    }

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
    let pinned_by = |row: &FarmRow| {
        if refuses_unpinned(settings, campaign, row) {
            Err(LeftOutReason::NotPinned)
        } else {
            Ok(0)
        }
    };
    // ! A reward's row follows « Only my pinned campaigns » of the row the campaign's link puts it
    // in; the categories the user chose take theirs, pinned or not.
    let reward = || link_row(settings, campaign).map_or(Ok(0), pinned_by);

    match row.kind {
        FarmRowKind::PriorityCategories => {
            priority_index(settings, campaign).map(|index| Ok(index as i64))
        }
        // ! A badge is owned once: another campaign giving the same one leaves nothing to earn.
        FarmRowKind::Badges => campaign
            .rewards_led_to(BenefitKind::Badge, now, &input.ignored)
            .any(|drop| !input.claimed.contains(drop.id.as_str()))
            .then(reward),
        FarmRowKind::InGameItems => campaign
            .leads_to(BenefitKind::InGameItem, now, &input.ignored)
            .then(reward),
        FarmRowKind::Emotes => campaign
            .leads_to(BenefitKind::Emote, now, &input.ignored)
            .then(reward),
        FarmRowKind::Linked => {
            (campaign.link_standing() != LinkStanding::NotLinked).then(|| pinned_by(row))
        }
        FarmRowKind::Unlinked => {
            (campaign.link_standing() == LinkStanding::NotLinked).then(|| pinned_by(row))
        }
    }
}

fn refuses_unpinned(settings: &AccountSettings, campaign: &Campaign, row: &FarmRow) -> bool {
    row.pinned_only && !settings.farm.pinned(&campaign.id)
}

// ! The enabled row a campaign belongs to by its publisher account.
fn link_row<'a>(settings: &'a AccountSettings, campaign: &Campaign) -> Option<&'a FarmRow> {
    let kind = if campaign.link_standing() == LinkStanding::NotLinked {
        FarmRowKind::Unlinked
    } else {
        FarmRowKind::Linked
    };

    settings.farm.row(kind).filter(|row| row.takes())
}

fn in_priority_row(settings: &AccountSettings, campaign: &Campaign) -> bool {
    settings
        .farm
        .row(FarmRowKind::PriorityCategories)
        .is_some_and(|row| row.enabled)
        && priority_index(settings, campaign).is_some()
}

// ! « Unlinked categories » is a filter, not only a row. What it refuses is not farmed, whatever other
// row would take it. Off, it refuses a campaign whose publisher account is not linked, unless it is
// pinned, placed by hand, or of a priority category the row lets pass. On with « Only my pinned
// campaigns », it refuses every such campaign that is not pinned.
fn unlinked_refusal(settings: &AccountSettings, campaign: &Campaign) -> Option<LeftOutReason> {
    if campaign.link_standing() != LinkStanding::NotLinked || settings.farm.pinned(&campaign.id) {
        return None;
    }

    let row = settings.farm.row(FarmRowKind::Unlinked)?;

    if row.takes() {
        row.pinned_only.then_some(LeftOutReason::NotPinned)
    } else {
        let passes = settings.farm.campaign_order.contains(&campaign.id)
            || (row.lets_priority_pass() && in_priority_row(settings, campaign));

        (!passes).then_some(LeftOutReason::NotLinked)
    }
}

// ! « Unlinked categories » off keeps it out: the user chose not to be told about its
// publisher account.
pub fn unlinked_off(settings: &AccountSettings, campaign: &Campaign) -> bool {
    unlinked_refusal(settings, campaign) == Some(LeftOutReason::NotLinked)
}

// ! The refusal of `unlinked_refusal` keeps out; else the first enabled row taking the
// campaign, with its position and the campaign's place within it; else the refusal of the first
// enabled row meant for it, or `RowOff`. A refusal names its row, if one is meant for the campaign:
// the one turned off, or the one taking only the pinned campaigns. A pinned campaign no enabled row
// takes is farmed in the place of its own row, though off.
pub fn row_of(
    input: &FarmInput<'_>,
    campaign: &Campaign,
    now: Timestamp,
) -> Result<(QueueReason, usize, i64), Refusal> {
    let settings = input.settings;
    let refused_by = |row: Option<FarmRowKind>, reason: LeftOutReason| Refusal {
        row,
        ..reason.into()
    };

    if let Some(reason) = unlinked_refusal(settings, campaign) {
        return Err(refused_by(Some(FarmRowKind::Unlinked), reason));
    }

    let pinned = settings.farm.pinned(&campaign.id);
    let mut by_pin = None;
    let mut refusal = None;
    let mut row_off = None;

    for (position, row) in settings.farm.rows.iter().enumerate() {
        if !row.takes() {
            let fit = row_fit(input, campaign, now, row);

            if fit.is_some() {
                row_off.get_or_insert(row.kind);
            }

            if let (true, None, Some(Ok(place))) = (pinned, by_pin, fit) {
                by_pin = Some((QueueReason::Pinned, position, place));
            }

            continue;
        }

        match row_fit(input, campaign, now, row) {
            Some(Ok(place)) => return Ok((row.kind.into(), position, place)),
            // ! A reward's row reads « Only my pinned campaigns » from the row the campaign's link
            // puts it in.
            Some(Err(reason)) => {
                refusal.get_or_insert_with(|| {
                    let asks = if row.pinned_only {
                        Some(row)
                    } else {
                        link_row(settings, campaign)
                    };

                    refused_by(asks.map(|row| row.kind), reason)
                });
            }
            None => {}
        }
    }

    by_pin.ok_or(refusal.unwrap_or(refused_by(row_off, LeftOutReason::RowOff)))
}
