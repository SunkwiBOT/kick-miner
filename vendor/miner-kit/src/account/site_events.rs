// ! What an installation tells its product site as it happens (the live
// status's `events`): a badge, a finished campaign, an account that
// needs the user, a big points gain, a prediction. Queued while linked and sent
// with the next live status; the site turns them into notifications on the
// user's devices. The app chooses which kinds leave (`SiteNotificationSettings`).

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};
use tokio::sync::Notify;

use super::stats::{utf16_prefix, Platform, MAX_ID_LENGTH, MAX_LOGIN_LENGTH, MAX_NAME_LENGTH};
use crate::ids::random_uuid_v4;
use crate::sync::locked;

pub const MAX_EVENTS_PER_REPORT: usize = 50;
// ! The site ignores an event older than this: it would notify too late.
pub const MAX_EVENT_AGE: SignedDuration = SignedDuration::from_hours(3);
pub const MAX_URL_LENGTH: usize = 512;
// ! Held while the site is out of reach, the oldest dropped first: past
// `MAX_EVENT_AGE` they would be ignored anyway.
pub const MAX_QUEUED_EVENTS: usize = 4 * MAX_EVENTS_PER_REPORT;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SiteEvent {
    pub id: String,
    pub occurred_at: Timestamp,
    pub platform: Platform,
    pub platform_account_id: String,
    pub platform_login: String,
    #[serde(flatten)]
    pub detail: SiteEventDetail,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SiteEventDetail {
    BadgeObtained { badge: BadgeEvent },
    CampaignFinished { campaign: CampaignEvent },
    ActionNeeded { action: ActionEvent },
    PointsGain { points: PointsGainEvent },
    PredictionStarted { prediction: PredictionEvent },
    PredictionEnded { prediction: PredictionEvent },
    PredictionWon { prediction: PredictionEvent },
    PredictionLost { prediction: PredictionEvent },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BadgeEvent {
    pub id: String,
    pub name: String,
    pub image_url: Option<String>,
    pub campaign_id: Option<String>,
    pub campaign_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CampaignEvent {
    pub id: String,
    pub name: String,
    pub game_name: Option<String>,
    pub drops_claimed: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ActionReason {
    SessionExpired,
    AccountLinkRequired,
    DropActionRequired,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionEvent {
    pub reason: ActionReason,
    pub campaign_id: Option<String>,
    pub campaign_name: Option<String>,
    pub drop_name: Option<String>,
    // ! Where to act (the publisher's account link page); `None` for an expired session.
    pub url: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PointsGainReason {
    PredictionWon,
    Milestone,
}

// ! `milestone` only for `Milestone`, `prediction_id` only for `PredictionWon`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PointsGainEvent {
    pub reason: PointsGainReason,
    pub channel_id: String,
    pub channel_login: String,
    pub gained: u64,
    pub balance: Option<u64>,
    pub milestone: Option<u64>,
    pub prediction_id: Option<String>,
}

// ! `outcome` and `stake` are the account's own bet; `payout` only for a win;
// `refunded` when the stake came back (an ended prediction with no winner).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PredictionEvent {
    pub id: String,
    pub title: String,
    pub channel_id: String,
    pub channel_login: String,
    pub outcome: Option<String>,
    pub stake: Option<u64>,
    pub payout: Option<u64>,
    pub refunded: bool,
}

// ! The kinds the user sends to the site, each with its own switch in the
// app's Notifications settings; a platform shows only those it has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "SiteNotificationSettingsType")
)]
#[serde(default)]
pub struct SiteNotificationSettings {
    pub badge_obtained: bool,
    pub campaign_finished: bool,
    pub action_needed: bool,
    pub points_gain: bool,
    pub prediction_started: bool,
    pub prediction_ended: bool,
    pub prediction_won: bool,
    pub prediction_lost: bool,
}

impl Default for SiteNotificationSettings {
    fn default() -> Self {
        Self {
            badge_obtained: true,
            campaign_finished: true,
            action_needed: true,
            points_gain: true,
            prediction_started: true,
            prediction_ended: true,
            prediction_won: true,
            prediction_lost: true,
        }
    }
}

impl SiteNotificationSettings {
    pub fn sends(&self, detail: &SiteEventDetail) -> bool {
        match detail {
            SiteEventDetail::BadgeObtained { .. } => self.badge_obtained,
            SiteEventDetail::CampaignFinished { .. } => self.campaign_finished,
            SiteEventDetail::ActionNeeded { .. } => self.action_needed,
            SiteEventDetail::PointsGain { .. } => self.points_gain,
            SiteEventDetail::PredictionStarted { .. } => self.prediction_started,
            SiteEventDetail::PredictionEnded { .. } => self.prediction_ended,
            SiteEventDetail::PredictionWon { .. } => self.prediction_won,
            SiteEventDetail::PredictionLost { .. } => self.prediction_lost,
        }
    }
}

impl SiteEvent {
    // ! Fitted to the contract's lengths: a name is cut, an id too long or
    // empty drops the event (a cut id would name another object), an optional
    // one becomes `None`, an address other than `https` too.
    pub fn new(
        platform: Platform,
        platform_account_id: &str,
        platform_login: &str,
        occurred_at: Timestamp,
        detail: SiteEventDetail,
    ) -> Option<Self> {
        Some(Self {
            id: random_uuid_v4(),
            occurred_at,
            platform,
            platform_account_id: id(platform_account_id)?,
            platform_login: name(platform_login, MAX_LOGIN_LENGTH)?,
            detail: detail.fitted()?,
        })
    }
}

impl SiteEventDetail {
    fn fitted(self) -> Option<Self> {
        Some(match self {
            Self::BadgeObtained { badge } => Self::BadgeObtained {
                badge: BadgeEvent {
                    id: id(&badge.id)?,
                    name: name(&badge.name, MAX_NAME_LENGTH)?,
                    image_url: badge.image_url.as_deref().and_then(url),
                    campaign_id: badge.campaign_id.as_deref().and_then(id),
                    campaign_name: optional_name(badge.campaign_name),
                },
            },
            Self::CampaignFinished { campaign } => Self::CampaignFinished {
                campaign: CampaignEvent {
                    id: id(&campaign.id)?,
                    name: name(&campaign.name, MAX_NAME_LENGTH)?,
                    game_name: optional_name(campaign.game_name),
                    drops_claimed: campaign.drops_claimed,
                },
            },
            Self::ActionNeeded { action } => Self::ActionNeeded {
                action: ActionEvent {
                    reason: action.reason,
                    campaign_id: action.campaign_id.as_deref().and_then(id),
                    campaign_name: optional_name(action.campaign_name),
                    drop_name: optional_name(action.drop_name),
                    url: action.url.as_deref().and_then(url),
                },
            },
            Self::PointsGain { points } => Self::PointsGain {
                points: PointsGainEvent {
                    channel_id: id(&points.channel_id)?,
                    channel_login: name(&points.channel_login, MAX_LOGIN_LENGTH)?,
                    gained: Some(points.gained).filter(|gained| *gained > 0)?,
                    milestone: points
                        .milestone
                        .filter(|_| points.reason == PointsGainReason::Milestone),
                    prediction_id: points
                        .prediction_id
                        .as_deref()
                        .and_then(id)
                        .filter(|_| points.reason == PointsGainReason::PredictionWon),
                    ..points
                },
            },
            Self::PredictionStarted { prediction } => Self::PredictionStarted {
                prediction: prediction.fitted(false)?,
            },
            Self::PredictionEnded { prediction } => Self::PredictionEnded {
                prediction: prediction.fitted(false)?,
            },
            Self::PredictionWon { prediction } => Self::PredictionWon {
                prediction: prediction.fitted(true)?,
            },
            Self::PredictionLost { prediction } => Self::PredictionLost {
                prediction: prediction.fitted(false)?,
            },
        })
    }
}

impl PredictionEvent {
    fn fitted(self, won: bool) -> Option<Self> {
        Some(Self {
            id: id(&self.id)?,
            title: name(&self.title, MAX_NAME_LENGTH)?,
            channel_id: id(&self.channel_id)?,
            channel_login: name(&self.channel_login, MAX_LOGIN_LENGTH)?,
            outcome: optional_name(self.outcome),
            payout: self.payout.filter(|_| won),
            ..self
        })
    }
}

fn id(value: &str) -> Option<String> {
    (!value.is_empty() && utf16_prefix(value, MAX_ID_LENGTH).len() == value.len())
        .then(|| value.to_owned())
}

fn name(value: &str, max: usize) -> Option<String> {
    Some(utf16_prefix(value.trim(), max))
        .filter(|kept| !kept.is_empty())
        .map(str::to_owned)
}

fn optional_name(value: Option<String>) -> Option<String> {
    value
        .as_deref()
        .and_then(|value| name(value, MAX_NAME_LENGTH))
}

fn url(value: &str) -> Option<String> {
    (value.starts_with("https://") && value.len() <= MAX_URL_LENGTH).then(|| value.to_owned())
}

// ! The queue the live status empties: shared by the app (which pushes) and
// the heartbeat (which sends), emptied when the user signs out.
#[derive(Clone, Default)]
pub struct SiteEvents {
    inner: Arc<Inner>,
}

#[derive(Default)]
struct Inner {
    queue: Mutex<VecDeque<SiteEvent>>,
    queued: Notify,
}

impl SiteEvents {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&self, event: SiteEvent) {
        let mut queue = locked(&self.inner.queue);

        if queue.len() == MAX_QUEUED_EVENTS {
            queue.pop_front();
        }

        queue.push_back(event);
        drop(queue);

        self.inner.queued.notify_one();
    }

    // ! Asks the live status for a report without queueing an event: the loop answers it as it
    // answers an event, a minute after the last report at the soonest.
    pub fn wake(&self) {
        self.inner.queued.notify_one();
    }

    pub fn len(&self) -> usize {
        locked(&self.inner.queue).len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn clear(&self) {
        locked(&self.inner.queue).clear();
    }

    // ! Up to one report's worth, the ones the site would ignore for their age left out.
    pub fn take(&self, now: Timestamp) -> Vec<SiteEvent> {
        let mut queue = locked(&self.inner.queue);

        queue.retain(|event| now.duration_since(event.occurred_at) < MAX_EVENT_AGE);

        let count = queue.len().min(MAX_EVENTS_PER_REPORT);

        queue.drain(..count).collect()
    }

    // ! A report that may succeed later (the site out of reach, busy or rate
    // limiting) gives its events back, ahead of the ones queued since.
    pub fn put_back(&self, events: Vec<SiteEvent>) {
        let mut queue = locked(&self.inner.queue);

        for event in events.into_iter().rev() {
            queue.push_front(event);
        }

        queue.truncate(MAX_QUEUED_EVENTS);
    }

    pub async fn queued(&self) {
        self.inner.queued.notified().await;
    }
}
