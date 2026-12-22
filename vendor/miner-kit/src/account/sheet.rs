// ! What each synced account is doing in detail (`PUT /me/miner-status/accounts`): one sheet per
// account the live status just listed with sync on, sent in bounded batches right after it. A
// sheet is a state, never a history: a batch that fails is not kept, the next report sends the
// sheets of that moment.

use bytes::Bytes;
use jiff::tz::Offset;
use jiff::Timestamp;
use serde::Serialize;
use url::Url;

use super::site_events::MAX_URL_LENGTH;
use super::stats::{Platform, MAX_LOGIN_LENGTH, MAX_NAME_LENGTH};
use super::status::{id, text, SentAt, STATUS_VERSION};

pub const DETAIL_PATH: &str = "me/miner-status/accounts";
pub const MAX_DETAIL_BATCH_SHEETS: usize = 25;
pub const MAX_DETAIL_BATCH_BYTES: usize = 64 * 1024;
pub const MAX_SHEET_BYTES: usize = 8 * 1024;
pub const MAX_SHEET_DROPS: usize = 20;
pub const MAX_SHEET_PROBLEMS: usize = 10;
pub const MAX_SHEET_NEXT: usize = 3;
pub const MAX_SHEET_SLOTS: usize = 4;
pub const MAX_VIEWERS: u64 = 100_000_000;
pub const MAX_BALANCE: u64 = 1_000_000_000_000;
pub const MAX_DROP_MINUTES: u32 = 100_000;

// ! A sheet over `MAX_SHEET_BYTES` keeps this many problems once its queue is gone.
const TRIMMED_PROBLEMS: usize = 5;

const SHEETS_PREFIX: &[u8] = b",\"sheets\":[";
const BATCH_SUFFIX: &[u8] = b"]}";

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AccountSheet {
    // ! Every channel the account watches now, in the app's own order.
    pub slots: Vec<SheetSlot>,
    // ! The campaign of the first Drops slot.
    pub campaign: Option<SheetCampaign>,
    // ! What the app shows with a « Why? »; never a choice of the user's.
    pub problems: Vec<SheetProblem>,
    // ! The queue after `campaign`.
    pub next: Vec<NextCampaign>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SlotPurpose {
    Drops,
    Points,
    // ! A slot waiting for a channel.
    Idle,
}

// ! The app's own reasons: its Drops queue's, then its points'. Each app sends its own subset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SlotReason {
    Ordered,
    PriorityCategories,
    SteamGames,
    SubscriberOnly,
    Badges,
    InGameItems,
    Emotes,
    Linked,
    Unlinked,
    StreakAtRisk,
    StreakBonus,
    Subscribed,
    ListOrder,
    MilestoneReached,
    Followed,
    Support,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetSlot {
    pub purpose: SlotPurpose,
    pub channel_id: String,
    pub channel_login: String,
    pub live: bool,
    pub viewers: Option<u64>,
    // ! The stream's category, or the campaign's game for a Drops slot.
    pub category_id: Option<String>,
    pub category_name: Option<String>,
    pub watching_since: Option<Timestamp>,
    pub reason: Option<SlotReason>,
    // ! Sent for a Drops slot only.
    pub campaign_id: Option<String>,
    // ! The account's channel points there.
    pub balance: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetCampaign {
    pub id: String,
    pub name: String,
    pub game_id: Option<String>,
    pub game_name: Option<String>,
    pub starts_at: Option<Timestamp>,
    pub ends_at: Option<Timestamp>,
    // ! In the bar's order. The site finds each one's picture in its own catalogue by its id.
    pub drops: Vec<SheetDrop>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SheetDropKind {
    InGameItem,
    Badge,
    Emote,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SheetDropState {
    Claimed,
    InProgress,
    Waiting,
    Blocked,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetDrop {
    pub id: String,
    pub name: String,
    pub kind: SheetDropKind,
    pub required_minutes: u32,
    pub current_minutes: u32,
    pub state: SheetDropState,
    // ! Sent for a blocked drop only.
    pub problem: Option<ProblemCode>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProblemCode {
    AccountLinkRequired,
    ClaimRefused,
    ClaimNotInInventory,
    SubRequired,
    Unfinishable,
    DropActionRequired,
    EventTriggered,
    EvolutionLocked,
    ChestNotHeld,
    EquipRefused,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetProblem {
    pub code: ProblemCode,
    pub campaign_id: Option<String>,
    pub campaign_name: Option<String>,
    pub game_name: Option<String>,
    pub drop_id: Option<String>,
    pub drop_name: Option<String>,
    // ! `None` lets the kit date it from when it first saw it.
    pub since: Option<Timestamp>,
    // ! Sent for `AccountLinkRequired` only: the publisher's link page the app opens.
    pub url: Option<String>,
}

// ! What tells two problems apart: a problem whose key the account did not have yet is new.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProblemKey {
    pub code: ProblemCode,
    pub campaign_id: Option<String>,
    pub drop_id: Option<String>,
}

impl SheetProblem {
    pub fn key(&self) -> ProblemKey {
        ProblemKey {
            code: self.code,
            campaign_id: self.campaign_id.clone(),
            drop_id: self.drop_id.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NextCampaign {
    pub id: String,
    pub name: String,
    pub game_name: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SheetWire<'a> {
    platform: Platform,
    platform_account_id: &'a str,
    platform_login: &'a str,
    slots: Vec<SlotWire<'a>>,
    campaign: Option<CampaignWire<'a>>,
    problems: Vec<ProblemWire<'a>>,
    next: Vec<NextWire<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SlotWire<'a> {
    purpose: SlotPurpose,
    channel_id: &'a str,
    channel_login: &'a str,
    live: bool,
    viewers: Option<u64>,
    category_id: Option<&'a str>,
    category_name: Option<&'a str>,
    watching_since: Option<Timestamp>,
    reason: Option<SlotReason>,
    campaign_id: Option<&'a str>,
    balance: Option<u64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CampaignWire<'a> {
    id: &'a str,
    name: &'a str,
    game_id: Option<&'a str>,
    game_name: Option<&'a str>,
    starts_at: Option<Timestamp>,
    ends_at: Option<Timestamp>,
    drops: Vec<DropWire<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DropWire<'a> {
    id: &'a str,
    name: &'a str,
    kind: SheetDropKind,
    required_minutes: u32,
    current_minutes: u32,
    state: SheetDropState,
    problem: Option<ProblemCode>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProblemWire<'a> {
    code: ProblemCode,
    campaign_id: Option<&'a str>,
    campaign_name: Option<&'a str>,
    game_name: Option<&'a str>,
    drop_id: Option<&'a str>,
    drop_name: Option<&'a str>,
    since: Option<Timestamp>,
    url: Option<&'a str>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct NextWire<'a> {
    id: &'a str,
    name: &'a str,
    game_name: Option<&'a str>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BatchHead {
    version: u8,
    sent_at: SentAt,
}

// ! One account's sheet as it leaves, and how many problems it kept: the live status counts
// them (`problemCount`), so « To fix » shows even when the batch then fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodedSheet {
    pub body: Bytes,
    pub problems: u8,
}

// ! Fitted to the contract: an object whose id is too long, or whose required name is empty, is
// left out; names and logins are cut. Over `MAX_SHEET_BYTES`, the queue goes first, then the
// problems past the first five, then the drops furthest from the one in progress. `None` for an
// account the status cannot name, or a sheet still too large with all of that gone.
pub fn encode_sheet(
    platform: Platform,
    platform_account_id: &str,
    platform_login: &str,
    sheet: &AccountSheet,
) -> Option<EncodedSheet> {
    let mut wire = SheetWire {
        platform,
        platform_account_id: id(platform_account_id)?,
        platform_login: text(platform_login, MAX_LOGIN_LENGTH)?,
        slots: sheet
            .slots
            .iter()
            .filter_map(slot_wire)
            .take(MAX_SHEET_SLOTS)
            .collect(),
        campaign: sheet.campaign.as_ref().and_then(campaign_wire),
        problems: problems_wire(&sheet.problems),
        next: sheet
            .next
            .iter()
            .filter_map(next_wire)
            .take(MAX_SHEET_NEXT)
            .collect(),
    };
    let mut body = serialized(&wire);

    if body.len() > MAX_SHEET_BYTES && !wire.next.is_empty() {
        wire.next.clear();
        body = serialized(&wire);
    }

    if body.len() > MAX_SHEET_BYTES && wire.problems.len() > TRIMMED_PROBLEMS {
        wire.problems.truncate(TRIMMED_PROBLEMS);
        body = serialized(&wire);
    }

    while body.len() > MAX_SHEET_BYTES {
        let drops = &mut wire.campaign.as_mut()?.drops;

        if drops.is_empty() {
            return None;
        }

        drops.remove(furthest_drop(drops));
        body = serialized(&wire);
    }

    Some(EncodedSheet {
        problems: u8::try_from(wire.problems.len()).unwrap_or(u8::MAX),
        body: body.into(),
    })
}

fn serialized<T: Serialize>(value: &T) -> Vec<u8> {
    serde_json::to_vec(value).expect("a sheet always serializes")
}

fn slot_wire(slot: &SheetSlot) -> Option<SlotWire<'_>> {
    Some(SlotWire {
        purpose: slot.purpose,
        channel_id: id(&slot.channel_id)?,
        channel_login: text(&slot.channel_login, MAX_LOGIN_LENGTH)?,
        live: slot.live,
        viewers: slot.viewers.map(|viewers| viewers.min(MAX_VIEWERS)),
        category_id: slot.category_id.as_deref().and_then(id),
        category_name: name(slot.category_name.as_deref()),
        watching_since: slot.watching_since,
        reason: slot.reason,
        campaign_id: slot
            .campaign_id
            .as_deref()
            .filter(|_| slot.purpose == SlotPurpose::Drops)
            .and_then(id),
        balance: slot.balance.map(|balance| balance.min(MAX_BALANCE)),
    })
}

fn campaign_wire(campaign: &SheetCampaign) -> Option<CampaignWire<'_>> {
    let mut in_progress = false;
    let mut drops: Vec<DropWire<'_>> = campaign
        .drops
        .iter()
        .filter_map(|drop| {
            let mut wire = drop_wire(drop)?;

            // ! At most one drop is in progress: a second one waits.
            if wire.state == SheetDropState::InProgress {
                if in_progress {
                    wire.state = SheetDropState::Waiting;
                }

                in_progress = true;
            }

            Some(wire)
        })
        .collect();

    while drops.len() > MAX_SHEET_DROPS {
        drops.remove(furthest_drop(&drops));
    }

    Some(CampaignWire {
        id: id(&campaign.id)?,
        name: text(&campaign.name, MAX_NAME_LENGTH)?,
        game_id: campaign.game_id.as_deref().and_then(id),
        game_name: name(campaign.game_name.as_deref()),
        starts_at: campaign.starts_at,
        ends_at: campaign.ends_at,
        drops,
    })
}

fn drop_wire(drop: &SheetDrop) -> Option<DropWire<'_>> {
    let required_minutes = drop.required_minutes.min(MAX_DROP_MINUTES);

    Some(DropWire {
        id: id(&drop.id)?,
        name: text(&drop.name, MAX_NAME_LENGTH)?,
        kind: drop.kind,
        required_minutes,
        current_minutes: drop.current_minutes.min(required_minutes),
        state: drop.state,
        problem: drop
            .problem
            .filter(|_| drop.state == SheetDropState::Blocked),
    })
}

// ! The drop the bar centres on: the one in progress, else the first not yet claimed.
fn furthest_drop(drops: &[DropWire<'_>]) -> usize {
    let anchor = drops
        .iter()
        .position(|drop| drop.state == SheetDropState::InProgress)
        .or_else(|| {
            drops
                .iter()
                .position(|drop| drop.state != SheetDropState::Claimed)
        })
        .unwrap_or(0);

    (0..drops.len())
        .max_by_key(|index| (index.abs_diff(anchor), *index))
        .unwrap_or(0)
}

// ! A Drop's own problem before a campaign merely left out, then newest first, an undated one last;
// one entry per problem.
fn problems_wire(problems: &[SheetProblem]) -> Vec<ProblemWire<'_>> {
    let mut kept: Vec<&SheetProblem> = Vec::with_capacity(problems.len());

    for problem in problems {
        if !kept.iter().any(|other| {
            other.code == problem.code
                && other.campaign_id == problem.campaign_id
                && other.drop_id == problem.drop_id
        }) {
            kept.push(problem);
        }
    }

    kept.sort_by_key(|problem| (problem.drop_id.is_none(), std::cmp::Reverse(problem.since)));

    kept.into_iter()
        .take(MAX_SHEET_PROBLEMS)
        .map(|problem| ProblemWire {
            code: problem.code,
            campaign_id: problem.campaign_id.as_deref().and_then(id),
            campaign_name: name(problem.campaign_name.as_deref()),
            game_name: name(problem.game_name.as_deref()),
            drop_id: problem.drop_id.as_deref().and_then(id),
            drop_name: name(problem.drop_name.as_deref()),
            since: problem.since,
            url: problem
                .url
                .as_deref()
                .filter(|_| problem.code == ProblemCode::AccountLinkRequired)
                .filter(|url| link_page(url)),
        })
        .collect()
}

// ! A link page the API takes as a URL: one it would refuse costs the whole batch, at every
// cycle while the problem lasts, so a malformed one leaves the problem without it.
fn link_page(address: &str) -> bool {
    address.len() <= MAX_URL_LENGTH
        && Url::parse(address).is_ok_and(|url| {
            url.scheme() == "https" && url.host_str().is_some_and(|host| !host.is_empty())
        })
}

fn next_wire(next: &NextCampaign) -> Option<NextWire<'_>> {
    Some(NextWire {
        id: id(&next.id)?,
        name: text(&next.name, MAX_NAME_LENGTH)?,
        game_name: name(next.game_name.as_deref()),
    })
}

fn name(value: Option<&str>) -> Option<&str> {
    value.and_then(|value| text(value, MAX_NAME_LENGTH))
}

// ! The next batch: the sheets from the first one, in order, up to `MAX_DETAIL_BATCH_SHEETS` and
// `MAX_DETAIL_BATCH_BYTES`, and how many it holds. Never empty while `sheets` is not: one sheet
// always fits.
pub fn encode_batch(sheets: &[EncodedSheet], now: Timestamp, offset: Offset) -> (Bytes, usize) {
    let head = BatchHead {
        version: STATUS_VERSION,
        sent_at: SentAt { at: now, offset },
    };
    let mut out = serde_json::to_vec(&head).expect("a batch head always serializes");

    out.pop();
    out.extend_from_slice(SHEETS_PREFIX);

    let mut budget = MAX_DETAIL_BATCH_BYTES.saturating_sub(out.len() + BATCH_SUFFIX.len());
    let mut kept = 0;

    for sheet in sheets.iter().take(MAX_DETAIL_BATCH_SHEETS) {
        let cost = sheet.body.len() + usize::from(kept > 0);

        if cost > budget {
            break;
        }

        if kept > 0 {
            out.push(b',');
        }

        out.extend_from_slice(&sheet.body);
        budget -= cost;
        kept += 1;
    }

    out.extend_from_slice(BATCH_SUFFIX);

    (out.into(), kept)
}
