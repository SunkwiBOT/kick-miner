use super::*;

use std::collections::{BTreeSet, HashSet};

use jiff::Timestamp;
use miner_kit::balances::BalanceOrder;
use miner_kit::follow_sync::{FollowSyncInterval, Listed};
use miner_kit::predictions::real_strategy;
use miner_kit::predictions::strategies::{invalid_strategies, strategies_of};
use serde::{Deserialize, Deserializer, Serialize};
use ts_rs::TS;

use crate::error::{Error, Result};
use crate::scheduler::SlotPurposeKind;

// ! An entry remembers the Kick category id and image from search so the
// scheduler can match by id and the interface can show art even without a
// running campaign; one without them is completed from the catalogue (see `catalog.rs`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "CategoryEntryType")]
pub struct CategoryEntry {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub id: Option<String>,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub box_art_url: Option<String>,
}

impl From<&str> for CategoryEntry {
    fn from(name: &str) -> Self {
        CategoryEntry {
            id: None,
            name: name.to_owned(),
            box_art_url: None,
        }
    }
}

impl CategoryEntry {
    pub(super) fn listed_id(&self) -> Option<&str> {
        self.id.as_deref().filter(|id| !id.is_empty())
    }

    // ! Two ids tell two categories apart; an entry with no id is matched by its name.
    pub(super) fn same_category(&self, other: &Self) -> bool {
        match (self.listed_id(), other.listed_id()) {
            (Some(a), Some(b)) => a == b,
            _ => self.name.trim().eq_ignore_ascii_case(other.name.trim()),
        }
    }
}

// ! A list never holds the same category twice: the first entry stays where it is, and takes the
// id and image of a later duplicate when it has none.
pub fn dedup_category_entries(entries: &mut Vec<CategoryEntry>) {
    let mut kept: Vec<CategoryEntry> = Vec::new();

    for entry in entries.drain(..) {
        match kept.iter_mut().find(|known| known.same_category(&entry)) {
            Some(known) if known.listed_id().is_none() && entry.listed_id().is_some() => {
                *known = entry;
            }
            Some(_) => {}
            None => kept.push(entry),
        }
    }

    *entries = kept;
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(rename = "DropsSettingsType")]
pub struct DropsSettings {
    pub auto_claim: bool,
    pub streamers_first: bool,
    // ! « For a Drop, prefer a channel the account follows »: after the listed ones, before the others.
    pub followed_first: bool,
}

impl Default for DropsSettings {
    fn default() -> Self {
        Self {
            auto_claim: true,
            streamers_first: true,
            followed_first: false,
        }
    }
}

// ! Kick exposes no per-channel streak: channel points are the only value a
// milestone can follow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum MilestoneKind {
    Points,
}

// ! What a reached milestone does to the channel's watching, strongest first.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize, TS,
)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum MilestoneAction {
    // ! « Stop watching it »: it stays in the list, unwatched for its points.
    #[default]
    Stop,
    // ! « Only when no other channel is live ».
    Alone,
    // ! « Watch it after the others »: the « Goal reached » rule ranks it.
    Last,
    // ! « Change nothing »: it only notifies.
    Keep,
}

// ! Reached once: its actions run that one time, and it stays listed as
// reached until it is changed or removed, or until the balance of its live
// channel drops under it again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "MilestoneType")]
pub struct Milestone {
    pub kind: MilestoneKind,
    pub value: u32,
    pub action: MilestoneAction,
    pub notify: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(rename = "StreamerSettingsType")]
pub struct StreamerSettings {
    pub login: String,
    pub enabled: bool,
    pub milestones: Vec<Milestone>,
    // ! The ones that bet on its predictions, by id (`ChannelPointsSettings::strategies`): one with
    // real points at most, a few with virtual ones. None: no bet goes there.
    pub strategies: Vec<String>,
    // ! Kept in the prediction history while it is on.
    pub record_predictions: bool,
}

impl Default for StreamerSettings {
    fn default() -> Self {
        Self {
            login: String::new(),
            enabled: true,
            milestones: Vec::new(),
            strategies: Vec::new(),
            record_predictions: true,
        }
    }
}

impl StreamerSettings {
    pub fn new(login: impl Into<String>) -> Self {
        Self {
            login: login.into(),
            ..Self::default()
        }
    }
}

// ! Followed channels are watched only to fill a points slot no listed
// streamer takes; a Kick streamer has no watch option of its own, so the
// switch is the whole setup.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(rename = "FollowsSettingsType")]
pub struct FollowsSettings {
    pub enabled: bool,
}

// ! What every channel added by « Add the channels I follow » is watched with, but what was
// changed by hand on one of them: a listed channel's options, apart from its switch and its goals.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(rename = "FollowSyncOptionsType")]
pub struct FollowSyncOptions {
    pub strategies: Vec<String>,
}

impl Listed for StreamerSettings {
    // ! Kick has no read of several channels at once: each listed one costs about 64 requests an
    // hour, and a refusal for too many pauses every account behind the same address.
    const SYNCED_MAX: Option<usize> = Some(100);

    type Options = FollowSyncOptions;

    fn added(login: &str, options: &FollowSyncOptions) -> Self {
        let mut streamer = Self::new(login);

        streamer.set_options(options.clone());

        streamer
    }

    fn login(&self) -> &str {
        &self.login
    }

    fn set_login(&mut self, login: String) {
        self.login = login;
    }

    fn options(&self) -> FollowSyncOptions {
        FollowSyncOptions {
            strategies: self.strategies.clone(),
        }
    }

    fn set_options(&mut self, options: FollowSyncOptions) {
        self.strategies = options.strategies;
    }
}

// ! « Add the channels I follow »: the followed channels enter the list by themselves, and leave
// it once unfollowed. What it did is kept apart (`miner_kit::follow_sync`).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(rename = "FollowSyncSettingsType")]
pub struct FollowSyncSettings {
    pub enabled: bool,
    pub interval: FollowSyncInterval,
    pub options: FollowSyncOptions,
    // ! The core's own count of the changes it made to the list, sent back as read: a page whose
    // copy is older never undoes them. 0 for a list copied from another account or a file.
    pub revision: u32,
}

// ! A rule of « Watch order »: the live listed channels compare rule by rule
// from the top, a rule deciding only between the channels the rules above it
// tie. Kick has no watch streak.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum PointsRule {
    // ! A channel with a channel points goal of the user's not reached yet.
    Goal,
    Subscribed,
    // ! The channel points balances, `balance_order` first.
    Balance,
    ListOrder,
    MilestoneReached,
}

impl PointsRule {
    // ! A new account's order.
    pub const ALL: [Self; 5] = [
        Self::Goal,
        Self::Subscribed,
        Self::Balance,
        Self::ListOrder,
        Self::MilestoneReached,
    ];

    // ! An order from before `Goal` takes it first.
    // One from before `Balance` takes it right before the list's own.
    pub(super) fn complete(mut order: Vec<Self>) -> Vec<Self> {
        if !order.contains(&Self::Goal) {
            order.insert(0, Self::Goal);
        }

        if !order.contains(&Self::Balance) {
            if let Some(list) = order.iter().position(|rule| *rule == Self::ListOrder) {
                order.insert(list, Self::Balance);
            }
        }

        order
    }
}

pub(super) fn complete_rules<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<Vec<PointsRule>, D::Error> {
    Vec::deserialize(deserializer).map(PointsRule::complete)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(rename = "ChannelPointsSettingsType")]
pub struct ChannelPointsSettings {
    // ! « Farm channel points »: off, no channel is watched for its points and no bet goes,
    // whatever the list holds; the list and its options stay for when it comes back on.
    pub enabled: bool,
    pub streamers: Vec<StreamerSettings>,
    // ! The named bet settings the channels choose from.
    #[ts(as = "Vec<BetStrategy>")]
    pub strategies: Vec<BetStrategy>,
    // ! « Watch order »: each rule exactly once, in the user's order.
    #[serde(deserialize_with = "complete_rules")]
    pub rule_order: Vec<PointsRule>,
    pub goal_priority: bool,
    pub subscriber_priority: bool,
    pub balance_priority: bool,
    pub balance_order: BalanceOrder,
    // ! Every prediction this account sees, bet on or not, kept for the Journal and its export, but on
    // the channels that say no (`StreamerSettings::record_predictions`).
    pub prediction_history: bool,
    // ! With each prediction kept: its numbers over time, what the bet was decided on and the
    // balances around it.
    pub prediction_details: bool,
    // ! How long the predictions are kept, details or not: `history_retention`, the Journal's own
    // time, until another is chosen.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub prediction_retention: Option<HistoryRetention>,
    pub follows: FollowsSettings,
    pub follow_sync: FollowSyncSettings,
}

impl ChannelPointsSettings {
    pub fn keep_unsaid_limits(&mut self, stored: &Self) {
        for strategy in &mut self.strategies {
            let before = stored.strategies.iter().find(|one| one.id == strategy.id);

            strategy
                .predictions
                .keep_unsaid_limit(before.map(|before| &before.predictions));
        }
    }
}

impl Default for ChannelPointsSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            streamers: Vec::new(),
            strategies: Vec::new(),
            rule_order: PointsRule::ALL.to_vec(),
            goal_priority: true,
            subscriber_priority: true,
            balance_priority: false,
            balance_order: BalanceOrder::default(),
            prediction_history: false,
            prediction_details: false,
            prediction_retention: None,
            follows: FollowsSettings::default(),
            follow_sync: FollowSyncSettings::default(),
        }
    }
}

impl ChannelPointsSettings {
    // ! The one strategy that bets real points on that channel, turned off or not.
    pub fn real_strategy(&self, streamer: &StreamerSettings) -> Option<&BetStrategy> {
        real_strategy(&self.strategies, &streamer.strategies)
    }

    // ! Its predictions matter to it: a strategy at work there, real or virtual.
    pub fn follows_predictions(&self, streamer: &StreamerSettings) -> bool {
        strategies_of(&self.strategies, &streamer.strategies)
            .any(|strategy| strategy.predictions.enabled)
    }

    pub fn records_predictions(&self, streamer: &StreamerSettings) -> bool {
        self.prediction_history && streamer.record_predictions
    }

    // ! What it bets there with real points, none while that channel or the strategy is off.
    fn real_bets(&self, streamer: &StreamerSettings) -> Option<&PredictionSettings> {
        self.real_strategy(streamer)
            .map(|strategy| &strategy.predictions)
            .filter(|bets| streamer.enabled && bets.enabled)
    }

    // ! Whether these settings let the account spend points by itself where
    // `stored` did not: a bet turned on for a watched streamer (new or turned
    // back on) or for the followed channels to come, a bet's own settings
    // changed while it is on, or « Farm channel points » turned back on over one.
    pub fn widens_spending(&self, stored: &Self) -> bool {
        let bets = |s: &StreamerSettings| self.real_bets(s).is_some();
        let to_come = |points: &Self| StreamerSettings {
            enabled: points.follow_sync.enabled,
            ..StreamerSettings::added("", &points.follow_sync.options)
        };
        let widens = |next: &StreamerSettings, before: Option<&StreamerSettings>| {
            let real = self.real_bets(next);

            real.is_some() && real != before.and_then(|before| stored.real_bets(before))
        };

        (self.enabled
            && !stored.enabled
            && (bets(&to_come(self)) || self.streamers.iter().any(bets)))
            || widens(&to_come(self), Some(&to_come(stored)))
            || self.streamers.iter().any(|next| {
                widens(
                    next,
                    stored.streamers.iter().find(|s| s.login == next.login),
                )
            })
    }
}

// ! The two watch-slot options, in `AccountSettings.slots_mode` (no
// `TWO_POINTS_CHANNELS`: Kick's single live session never credits a Drop beside two points
// channels, unlike Twitch's separate beacon and video signals).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum SlotsMode {
    #[default]
    OnePointsChannel,
    SingleChannel,
}

// ! A tip or suggestion of the dashboard that the user closed for one account: it never shows
// there again, whatever brings its reason back, and its « ? » shows it on demand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum NoticeKey {
    FreePlaces,
    PredictionHistory,
    // ! A campaign's link problem, told in its own sheet.
    CampaignLink,
    // ! What a pin and « Only my pinned campaigns » farm changed with an update.
    PinnedRules,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(default)]
#[ts(rename = "AccountSettingsType")]
pub struct AccountSettings {
    pub enabled: bool,
    pub farm: FarmSettings,
    pub drops: DropsSettings,
    pub channel_points: ChannelPointsSettings,
    pub exclusions: Exclusions,
    pub slots_mode: SlotsMode,
    // ! Only read while `slots_mode` is `SingleChannel`: the two sides, in the order the single
    // slot tries them. Each side is only tried while its master switch (`farm.masters`,
    // `channel_points.enabled`) lets it farm; with nothing to farm on either side the account
    // watches nothing.
    pub single_priority: Vec<SlotPurposeKind>,
    pub proxy: String,
    // ! When no drops or points target is running, watch a live channel so
    // the account's level/XP and daily reward keep progressing.
    pub watch_idle_for_xp: bool,
    // ! Auto-opens the Daily Reward and event cases the moment they are
    // claimable, same spirit as `drops.auto_claim`; on by default.
    pub auto_open_cases: bool,
    // ! « Send stats to Kick Alerts »: this account's hourly stats and its
    // live status (what it farms) sent while the app is signed in, never
    // signed out. On for an account that stored no value; a stored off stays
    // off. Off, the live status lists it with sync off, nothing more
    // (`SiteAccount`).
    pub sync_account: bool,
    // ! A timed pause: cleared automatically once past, by hand on resume, or
    // replaced by a new one. Independent from `enabled`, the manual switch
    // that "until I resume" turns off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub paused_until: Option<Timestamp>,
    // ! Only `DismissNotice` adds to it, nothing takes one back: a settings save keeps the stored
    // set (`set_account_settings`).
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    #[ts(optional, as = "Option<BTreeSet<NoticeKey>>")]
    pub dismissed_notices: BTreeSet<NoticeKey>,
}

impl Default for AccountSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            farm: FarmSettings::default(),
            drops: DropsSettings::default(),
            channel_points: ChannelPointsSettings::default(),
            exclusions: Exclusions::default(),
            slots_mode: SlotsMode::default(),
            single_priority: vec![SlotPurposeKind::Drop, SlotPurposeKind::Points],
            proxy: String::new(),
            watch_idle_for_xp: true,
            auto_open_cases: true,
            sync_account: true,
            paused_until: None,
            dismissed_notices: BTreeSet::new(),
        }
    }
}

impl AccountSettings {
    // ! « Farm Drops » on: some campaign may be farmed.
    pub fn farms_campaigns(&self) -> bool {
        self.farm.masters.drops
    }

    pub fn farms_points(&self) -> bool {
        self.channel_points.enabled
    }

    pub fn bets_on(&self, streamer: &StreamerSettings) -> bool {
        self.farms_points()
            && self
                .channel_points
                .real_strategy(streamer)
                .is_some_and(|strategy| strategy.predictions.enabled)
    }

    // ! The Drops never followed nor claimed.
    pub fn ignored_drop_ids(&self) -> Vec<String> {
        self.exclusions.ignored_drop_ids()
    }

    pub fn slots(&self) -> usize {
        let max = if self.farms_points() {
            MAX_WATCHED_CHANNELS
        } else {
            KICK_DROPS_CHANNELS
        };
        let wanted = match self.slots_mode {
            SlotsMode::SingleChannel => 1,
            SlotsMode::OnePointsChannel => MAX_WATCHED_CHANNELS,
        };

        wanted.min(max) as usize
    }

    // ! The side `SingleChannel` tries first; a value the UI has not set yet falls back to
    // campaigns first.
    pub fn single_priority_first(&self) -> SlotPurposeKind {
        self.single_priority
            .first()
            .copied()
            .unwrap_or(SlotPurposeKind::Drop)
    }

    // ! An excluded channel of the list is farmed as one turned off. Gives the ones it turned off,
    // for `turn_on` to give the user's own list back.
    pub fn turn_off_excluded(&mut self) -> HashSet<String> {
        let exclusions = &self.exclusions;

        self.channel_points
            .streamers
            .iter_mut()
            .filter(|streamer| streamer.enabled && exclusions.excludes_channel(&streamer.login))
            .map(|streamer| {
                streamer.enabled = false;

                streamer.login.clone()
            })
            .collect()
    }

    pub fn turn_on(&mut self, logins: &HashSet<String>) {
        for streamer in &mut self.channel_points.streamers {
            streamer.enabled |= logins.contains(&streamer.login);
        }
    }

    // ! The inverse of `AccountSettingsPatch::apply`: the field a patch
    // covers, taken out of a full settings value.
    pub fn into_patch(self) -> AccountSettingsPatch {
        AccountSettingsPatch { proxy: self.proxy }
    }

    // ! The one credential an account's settings hold, sealed at rest by the
    // store.
    pub(crate) fn secrets_mut(&mut self) -> [(&'static str, &mut String); 1] {
        [("proxy", &mut self.proxy)]
    }

    pub fn validate(&self) -> Result<()> {
        short("proxy", &self.proxy)?;
        self.farm.validate()?;
        self.exclusions.validate()?;

        let order = &self.channel_points.rule_order;

        if order.len() != PointsRule::ALL.len()
            || PointsRule::ALL.iter().any(|rule| !order.contains(rule))
        {
            return Err(Error::InvalidRequest(
                "channel_points.rule_order must hold each rule once".into(),
            ));
        }

        if self.single_priority.len() != 2
            || !self.single_priority.contains(&SlotPurposeKind::Drop)
            || !self.single_priority.contains(&SlotPurposeKind::Points)
        {
            return Err(Error::InvalidRequest(
                "single_priority must hold each kind once".into(),
            ));
        }

        let points = &self.channel_points;
        let chosen = points
            .streamers
            .iter()
            .map(|streamer| streamer.strategies.as_slice())
            .chain([points.follow_sync.options.strategies.as_slice()]);

        if let Some(field) = invalid_strategies(&points.strategies, chosen) {
            return invalid(field);
        }

        self.channel_points
            .streamers
            .iter()
            .try_for_each(|streamer| {
                short("login", &streamer.login)?;
                validate_milestones(&streamer.milestones)
            })
    }
}

fn validate_milestones(milestones: &[Milestone]) -> Result<()> {
    if milestones.len() > MILESTONES_MAX {
        return invalid("milestones");
    }

    for (index, milestone) in milestones.iter().enumerate() {
        let bounds = match milestone.kind {
            MilestoneKind::Points => &MILESTONE_POINTS,
        };

        within("milestones.value", milestone.value, bounds)?;

        if milestone.action == MilestoneAction::Keep && !milestone.notify {
            return Err(Error::InvalidRequest(
                "a milestone changes the watching, notifies, or both".into(),
            ));
        }

        if milestones[..index]
            .iter()
            .any(|other| other.kind == milestone.kind && other.value == milestone.value)
        {
            return Err(Error::InvalidRequest(
                "a channel holds each milestone once".into(),
            ));
        }
    }

    Ok(())
}

// ! What the bulk token-import settings step edits, applied over
// `AccountSettings::default()` for a new account or over an existing one's
// stored settings when the import is asked to overwrite them: every other
// field (mode, farm list, slots, streamers, exclusions…) is never
// touched by a batch: the import setup wizard that runs after the import
// applies those through `saveAccountSettings` like any other account, never
// through this patch.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "AccountSettingsPatchType")]
pub struct AccountSettingsPatch {
    pub proxy: String,
}

impl AccountSettingsPatch {
    pub fn validate(&self) -> Result<()> {
        short("proxy", &self.proxy)
    }

    // ! Lets the bulk-import settings step start from the backend's own
    // defaults instead of a hand-copied mirror that could drift from them.
    pub fn defaults() -> Self {
        AccountSettings::default().into_patch()
    }

    pub fn apply(self, mut base: AccountSettings) -> AccountSettings {
        base.proxy = self.proxy;
        base
    }
}
