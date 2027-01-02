use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use jiff::{Timestamp, ToSpan};
use miner_kit::notifications::format::{percent, variables as var, Line, Topic, CHANNEL_MARK};
use miner_kit::notifications::{
    self as kit, Brand, Context, DropMilestones, Kinds, Layout, Notice, NotificationFormat,
    NotificationMode, NotificationPreviewEntry, NotificationPreviewRequest, NotificationSample,
    Targets,
};
use miner_kit::sync::{read_locked, write_locked};
use miner_kit::tz::MomentFormat;
use miner_kit::updates;

pub use miner_kit::notifications::{NotificationTarget, NotificationTestRequest};

use crate::api::{InstallKind, NotificationTest};
use crate::config::{FarmRowKind, GlobalSettings, NotificationEvents, NotificationSettings};
use crate::error::{Error, Result};
use crate::events::{EventContext, EventKind, MinerEvent};
use crate::i18n;
use crate::requests::{RequestKind, RequestLog};
use miner_kit::predictions::BetResult;

pub static BRAND: Brand = Brand {
    platform: "Kick",
    channel_url: "https://kick.com/",
    category_url: "https://kick.com/category/",
    search_url: "https://kick.com/search?query=",
    cdn_hosts: &["kick.com"],
    logo: include_bytes!("../assets/notify-test/logo.png"),
    logo_url: concat!(
        env!("CARGO_PKG_REPOSITORY"),
        "/raw/HEAD/ui/public/avatar.png"
    ),
    site_url: crate::account::SITE_URL,
    normalize_login: crate::logins::normalize_login,
    text: i18n::text,
    redact: crate::logs::redact,
    merge_horizon: crate::miner::account::STREAM_CHANGE_SPREAD,
};

const KINDS: Kinds<RequestKind> = Kinds {
    discord: RequestKind::Discord,
    telegram: RequestKind::Telegram,
    ntfy: RequestKind::Ntfy,
    webhook: RequestKind::Webhook,
    picture: RequestKind::Picture,
};

#[cfg(feature = "notify-rust")]
pub type DesktopNotifier = kit::desktop::DesktopNotifier<RequestKind>;

#[cfg(feature = "notify-rust")]
pub async fn open_desktop(
    data_dir: &std::path::Path,
    identity: kit::desktop::Identity<'_>,
    requests: RequestLog,
    install_kind: InstallKind,
) -> DesktopNotifier {
    DesktopNotifier::open(
        data_dir,
        identity,
        &crate::app(install_kind),
        &BRAND,
        requests,
        KINDS.picture,
    )
    .await
}

// ! Every event the user can switch on, by its settings key, and what its
// line may name.
pub const EVENTS: [(&str, Topic); 16] = [
    ("drop_claimed", Topic::Drops),
    ("drop_ready", Topic::Drops),
    ("drop_progress", Topic::Drops),
    ("campaign_set_aside", Topic::Drops),
    ("drop_unlinked", Topic::Drops),
    ("campaign_unlinked", Topic::Drops),
    ("prediction_placed", Topic::BetPlaced),
    ("prediction_result", Topic::BetResult),
    ("betting_stopped", Topic::Points),
    ("stream_online", Topic::Other),
    ("stream_offline", Topic::Other),
    ("session_expired", Topic::Other),
    ("errors", Topic::Other),
    ("update_available", Topic::Update),
    ("level_up", Topic::Other),
    ("reward_claimed", Topic::Other),
];

pub fn variables(key: &str) -> Option<&'static [&'static str]> {
    EVENTS
        .iter()
        .find(|(event, _)| *event == key)
        .map(|(_, topic)| topic.variables())
}

// ! The switch an event answers to, and the key its own line is saved under.
pub fn event_key(kind: EventKind) -> Option<&'static str> {
    match kind {
        EventKind::DropClaimed | EventKind::CampaignFinished => Some("drop_claimed"),
        EventKind::DropReady | EventKind::CampaignReady => Some("drop_ready"),
        EventKind::DropProgress => Some("drop_progress"),
        EventKind::CampaignSetAside | EventKind::CampaignRetried => Some("campaign_set_aside"),
        EventKind::DropUnlinked => Some("drop_unlinked"),
        EventKind::CampaignUnlinked => Some("campaign_unlinked"),
        EventKind::PredictionPlaced => Some("prediction_placed"),
        EventKind::PredictionResult => Some("prediction_result"),
        EventKind::BettingStopped => Some("betting_stopped"),
        EventKind::StreamOnline => Some("stream_online"),
        EventKind::StreamOffline => Some("stream_offline"),
        EventKind::SessionExpired => Some("session_expired"),
        EventKind::Error => Some("errors"),
        EventKind::UpdateAvailable | EventKind::VersionUpdated => Some("update_available"),
        EventKind::LevelUp => Some("level_up"),
        EventKind::RewardClaimed => Some("reward_claimed"),
        // ! No switch and no line of its own (see `wanted`): the compact line.
        EventKind::MilestoneReached => None,
        // ! Its own switch (see `wanted`), not a custom-template line.
        EventKind::ChatMention => None,
        EventKind::Info
        | EventKind::WatchStarted
        | EventKind::WatchStopped
        | EventKind::PointsEarned
        | EventKind::PointsSpent
        | EventKind::PredictionSkipped
        | EventKind::LoginCompleted
        | EventKind::LoginRefreshed
        | EventKind::Paused
        | EventKind::Resumed => None,
    }
}

pub fn wanted(events: &NotificationEvents, kind: EventKind) -> bool {
    match kind {
        // ! Sent only for a milestone set to notify: that setting is the switch.
        EventKind::MilestoneReached => true,
        // ! No custom line of its own (unlike every other switch, see `event_key`): a mention
        // always reads as its one built sentence.
        EventKind::ChatMention => events.chat_mention,
        _ => event_key(kind).is_some_and(|key| events.enabled(key)),
    }
}

pub fn progress_wanted(milestones: &DropMilestones, event: &MinerEvent) -> bool {
    if event.kind != EventKind::DropProgress {
        return true;
    }

    let context = &event.context;
    let (Some(previous), Some(current), Some(required)) =
        (context.previous_minutes, context.current, context.required)
    else {
        return false;
    };

    milestones.crossed(percent(previous, required), percent(current, required))
}

// ! An account whose notifications are off tells the desktop nothing either; a new version is
// about no account. A silent event stays in the journal, as on every other target.
pub fn desktop_wanted(settings: &NotificationSettings, event: &MinerEvent) -> bool {
    match event.kind {
        EventKind::UpdateAvailable => settings.system_update,
        _ => {
            settings.system
                && !event.silent
                && wanted(&settings.events, event.kind)
                && kit::account_notified(&settings.muted_accounts, &event.account_id)
                && progress_wanted(&settings.drop_milestones, event)
        }
    }
}

// ! The web dashboard's « Browser notifications »: the desktop's events, a new version apart (the
// dashboard tells that one itself, once per browser).
pub fn browser_wanted(settings: &NotificationSettings, event: &MinerEvent) -> bool {
    settings.browser
        && !event.silent
        && !matches!(
            event.kind,
            EventKind::UpdateAvailable | EventKind::VersionUpdated
        )
        && wanted(&settings.events, event.kind)
        && kit::account_notified(&settings.muted_accounts, &event.account_id)
        && progress_wanted(&settings.drop_milestones, event)
}

// ! Tagged with the event's journal id: every open dashboard shows it under the same tag.
pub fn browser_notice(event: MinerEvent, settings: &GlobalSettings) -> kit::BrowserNotice {
    let tag = format!("event-{}", event.id);

    kit::BrowserNotice::of(&BRAND, &notice(event, settings), tag)
}

fn targets(settings: &NotificationSettings) -> Targets {
    Targets {
        discord: settings.discord.clone(),
        telegram: settings.telegram.clone(),
        ntfy: settings.ntfy.clone(),
        webhook: settings.webhook.clone(),
    }
}

// ! What a day's summary says, for the desktop app and the open dashboards.
pub struct DaySummary {
    pub day: jiff::civil::Date,
    // ! The one account it is about, by login.
    pub account: Option<String>,
    pub notice: Notice,
    // ! « System notifications » and « Browser notifications ».
    pub system: bool,
    pub browser: bool,
}

impl DaySummary {
    // ! Tagged by its day and its account: every open dashboard shows it under the same tag.
    pub fn browser_notice(&self) -> kit::BrowserNotice {
        let tag = match &self.account {
            Some(account) => format!("summary-{}-{account}", self.day),
            None => format!("summary-{}", self.day),
        };

        kit::BrowserNotice::of(&BRAND, &self.notice, tag)
    }
}

pub(crate) async fn open_images(
    data_dir: &std::path::Path,
    requests: RequestLog,
    install_kind: InstallKind,
) -> Result<kit::ImageCache<RequestKind>> {
    Ok(kit::ImageCache::open(
        data_dir,
        &crate::app(install_kind),
        &BRAND,
        requests,
        KINDS.picture,
    )
    .await?)
}

// ! The language a message is written in, and how it writes a moment.
#[derive(Clone)]
struct Voice {
    language: &'static str,
    moments: MomentFormat,
}

impl Voice {
    fn of(settings: &GlobalSettings) -> Self {
        Self {
            language: i18n::resolve(settings.notification_language()),
            moments: settings.moments(),
        }
    }
}

struct Choice {
    events: NotificationEvents,
    format: NotificationFormat,
    milestones: DropMilestones,
    muted: Vec<String>,
    voice: Voice,
}

impl Choice {
    fn of(settings: &GlobalSettings) -> Self {
        let notifications = &settings.notifications;

        Self {
            events: notifications.events.clone(),
            format: notifications.format.clone(),
            milestones: notifications.drop_milestones.clone(),
            muted: notifications.muted_accounts.clone(),
            voice: Voice::of(settings),
        }
    }
}

#[derive(Clone)]
pub struct Notifier {
    sender: kit::Notifier<RequestKind>,
    choice: Arc<RwLock<Choice>>,
}

impl Notifier {
    pub fn new(
        settings: &GlobalSettings,
        requests: RequestLog,
        install_kind: InstallKind,
    ) -> Result<Self> {
        let sender = kit::Notifier::new(
            &crate::app(install_kind),
            &BRAND,
            KINDS,
            requests,
            targets(&settings.notifications),
        )?;

        Ok(Self {
            sender,
            choice: Arc::new(RwLock::new(Choice::of(settings))),
        })
    }

    pub fn update(&self, settings: &GlobalSettings) {
        self.sender.update(targets(&settings.notifications));
        *write_locked(&self.choice) = Choice::of(settings);
    }

    fn language(&self) -> &'static str {
        read_locked(&self.choice).voice.language
    }

    pub fn notify(&self, event: MinerEvent) {
        let notice = {
            let choice = read_locked(&self.choice);

            if event.silent
                || !wanted(&choice.events, event.kind)
                || !kit::account_notified(&choice.muted, &event.account_id)
                || !progress_wanted(&choice.milestones, &event)
            {
                return;
            }

            formatted(event, &choice.voice, &choice.format)
        };

        self.sender.notify(notice);
    }

    // ! Every event as Discord and Telegram would show it with the settings
    // typed on the page, once per sample, its default line in that language,
    // and what is wrong with each event's own line. A stream going online or
    // offline also shows once as several accounts tell it together.
    pub fn preview(
        &self,
        request: &NotificationPreviewRequest,
        language: &'static str,
        recent: &Recent,
    ) -> Vec<NotificationPreviewEntry> {
        let voice = Voice {
            language,
            moments: read_locked(&self.choice).voice.moments.clone(),
        };

        EVENTS
            .iter()
            .map(|(key, topic)| {
                let problem = request
                    .format
                    .templates
                    .get(*key)
                    .filter(|template| !template.trim().is_empty())
                    .and_then(|template| kit::format::check(template, topic.variables()).err());
                let mut previews: Vec<_> = preview_events(key, language, request, recent)
                    .into_iter()
                    .map(|event| {
                        self.sender
                            .preview(&formatted(event, &voice, &request.format), request.identity)
                    })
                    .collect();

                if let Some(notice) = merged_sample(key, &voice, request, recent) {
                    previews.push(self.sender.preview(&notice, request.identity));
                }

                NotificationPreviewEntry {
                    event: (*key).to_owned(),
                    variables: topic
                        .variables()
                        .iter()
                        .map(|name| (*name).to_owned())
                        .collect(),
                    default_template: default_template(language, key).unwrap_or_default(),
                    previews,
                    problem,
                }
            })
            .collect()
    }

    // ! About no account: never held back by an account's own switch.
    pub fn notify_day(&self, notice: Notice) {
        self.sender.notify(notice);
    }

    pub fn preview_day(&self, notice: &Notice) -> kit::NotificationPreview {
        self.sender.preview(notice, true)
    }

    pub fn validate_adhoc(&self, request: &NotificationTestRequest) -> Result<()> {
        Ok(self.sender.validate(request)?)
    }

    pub fn set_public_dashboard(&self, public: bool) {
        self.sender.set_public_dashboard(public);
    }

    pub fn public_dashboard(&self) -> bool {
        self.sender.public_dashboard()
    }

    pub fn check_webhook(&self, settings: &NotificationSettings) -> Result<()> {
        Ok(self.sender.check_webhook(&settings.webhook)?)
    }

    pub fn check_ntfy(&self, settings: &NotificationSettings) -> Result<()> {
        Ok(self.sender.check_ntfy(&settings.ntfy)?)
    }

    pub async fn test_adhoc(&self, request: NotificationTestRequest) -> NotificationTest {
        self.test_with(request, sample_in(self.language())).await
    }

    pub async fn test_with(
        &self,
        request: NotificationTestRequest,
        notice: Notice,
    ) -> NotificationTest {
        let target = request.target();
        let problem = self
            .sender
            .test(request, notice)
            .await
            .err()
            .map(|error| Error::from(error).code());

        NotificationTest { target, problem }
    }

    pub fn shutdown(&self) {
        self.sender.shutdown();
    }
}

// ! The event as a notification in that language, its secrets masked, in
// full: the desktop's and the webhook's.
pub fn notice(event: MinerEvent, settings: &GlobalSettings) -> Notice {
    let voice = Voice::of(settings);

    notice_of(
        redacted(localized(event, voice.language)),
        &voice,
        None,
        Layout::Full,
    )
}

// ! The event as Discord and Telegram get it: in full, as the compact line,
// or as the user's own line for its kind.
fn formatted(event: MinerEvent, voice: &Voice, format: &NotificationFormat) -> Notice {
    let language = voice.language;
    // ! Read before the title becomes the sentence: the line links its channel where it stands.
    let sentence = i18n::notice_text(language, &event, Some(CHANNEL_MARK))
        .unwrap_or_else(|| i18n::event_text(language, &event));
    let sentence = crate::logs::redact(&sentence).into_owned();
    let event = redacted(localized(event, language));
    let layout = layout(&event, language, format, &sentence);

    notice_of(event, voice, None, layout)
}

fn layout(
    event: &MinerEvent,
    language: &'static str,
    format: &NotificationFormat,
    sentence: &str,
) -> Layout {
    if format.mode == NotificationMode::Normal {
        return Layout::Full;
    }

    let template_key = match event.kind {
        EventKind::CampaignFinished | EventKind::CampaignRetried => None,
        // ! Several Drops ready at once: the line names one.
        EventKind::DropReady | EventKind::CampaignReady if event.context.drop_name.is_none() => {
            None
        }
        kind => event_key(kind),
    };
    let channel = channel_of(&event.context).is_some();
    let line = template_key
        .and_then(|key| {
            format.template(key, || {
                (event.kind != EventKind::VersionUpdated)
                    .then(|| default_template(language, key))
                    .flatten()
            })
        })
        .and_then(|template| Line::template(&template, |name| value(event, language, name)))
        .filter(|line| line.shows_text(channel))
        .unwrap_or_else(|| Line::sentence(icon_for(event.kind), sentence));

    Layout::Line {
        line,
        image: format.show_image,
    }
}

// ! The line an event reads in the custom format until the user writes their own, in the
// notifications' language.
pub fn default_template(language: &str, key: &str) -> Option<String> {
    let text = match key {
        "drop_claimed" => "notify_default_drop_claimed",
        "drop_ready" => "notify_default_drop_ready",
        "drop_progress" => "notify_default_drop_progress",
        "campaign_set_aside" => "notify_default_campaign_set_aside",
        "drop_unlinked" => "notify_default_drop_unlinked",
        "campaign_unlinked" => "notify_default_campaign_unlinked",
        "prediction_placed" => "notify_default_prediction_placed",
        "prediction_result" => "notify_default_prediction_result",
        "betting_stopped" => "notify_default_betting_stopped",
        "stream_online" => "notify_default_stream_online",
        "stream_offline" => "notify_default_stream_offline",
        "session_expired" => "notify_default_session_expired",
        "errors" => "notify_default_errors",
        "update_available" => "notify_default_update_available",
        "level_up" => "notify_default_level_up",
        "reward_claimed" => "notify_default_reward_claimed",
        _ => return None,
    };

    Some(i18n::text(language, text, &[]))
}

fn channel_of(context: &EventContext) -> Option<&str> {
    context
        .channel_name
        .as_deref()
        .or(context.channel.as_deref())
        .filter(|name| !name.is_empty())
}

// ! The points an event moved, as a positive amount.
fn points_of(event: &MinerEvent) -> Option<i64> {
    let context = &event.context;

    match event.kind {
        EventKind::PredictionPlaced | EventKind::BettingStopped => context.points,
        EventKind::PredictionResult => match context.bet_result {
            Some(BetResult::Win) => context.points_won,
            // ! None: lost for want of a result.
            Some(BetResult::Lose | BetResult::Refund) | None => context.staked,
        },
        _ => None,
    }
}

fn bet_result(event: &MinerEvent) -> Option<BetResult> {
    event.context.bet_result
}

// ! None for a bet this app knows nothing of: one placed by hand, whose result alone is told.
fn stake_of(event: &MinerEvent) -> Option<i64> {
    match event.kind {
        EventKind::PredictionPlaced => event.context.points,
        EventKind::PredictionResult => event.context.staked,
        _ => None,
    }
    .filter(|stake| *stake > 0)
}

fn value(event: &MinerEvent, language: &str, name: &str) -> Option<String> {
    let context = &event.context;
    let count = |value: i64| i18n::number(language, value);

    match name {
        var::ACCOUNT => Some(event.account_label().to_owned()).filter(|name| !name.is_empty()),
        var::CHANNEL => context.channel.clone().filter(|login| !login.is_empty()),
        var::EVENT => Some(i18n::event_label(language, event)),
        var::MESSAGE => Some(event.title.clone()),
        var::GAME => context.category.clone(),
        var::POINTS => points_of(event).map(count),
        var::BALANCE => context.balance.map(count),
        var::CAMPAIGN => context.campaign_name.clone(),
        var::REWARD => context.drop_name.clone(),
        var::MINUTES => context.current.map(|minutes| count(i64::from(minutes))),
        var::REQUIRED => context.required.map(|minutes| count(i64::from(minutes))),
        var::PROGRESS => context
            .current
            .zip(context.required)
            .map(|(current, required)| {
                i18n::text(
                    language,
                    "notify_fact_progress",
                    &[("progress", &percent(current, required).to_string())],
                )
            }),
        var::LINK => link(event, language),
        var::CURRENT_VERSION => match event.kind {
            EventKind::VersionUpdated => context.previous_version.clone(),
            _ => Some(crate::VERSION.to_owned()),
        },
        var::NEW_VERSION => context.version.clone(),
        var::RESULT => bet_result(event).map(|result| {
            let key = match result {
                BetResult::Win => "bets_state_won",
                BetResult::Lose => "bets_state_lost",
                BetResult::Refund => "bets_state_refunded",
            };

            i18n::text(language, key, &[])
        }),
        var::RESULT_ICON => bet_result(event).map(|result| {
            match result {
                BetResult::Win => "🟢",
                BetResult::Lose => "🔴",
                BetResult::Refund => "⚪",
            }
            .to_owned()
        }),
        var::PROFIT => bet_result(event)
            .zip(stake_of(event))
            .map(|(result, stake)| {
                let net = result.net(stake, context.points_won.unwrap_or_default());

                format!("{}{}", if net > 0 { "+" } else { "" }, count(net))
            }),
        var::STAKE => stake_of(event).map(count),
        var::OUTCOME => context.outcome.clone(),
        var::ODDS => context.odds.map(|odds| i18n::odds(language, odds)),
        _ => None,
    }
}

// ! A new version's release notes, else the page of the event's category on kick-alerts.com,
// in the notification's language.
fn link(event: &MinerEvent, language: &str) -> Option<String> {
    let context = &event.context;

    match event.kind {
        EventKind::UpdateAvailable | EventKind::VersionUpdated => context
            .version
            .as_deref()
            .map(|version| updates::release_page(crate::REPOSITORY_URL, version)),
        _ => context
            .page
            .as_deref()
            .map(|page| kit::format::site_link(&crate::account::site_address(), language, page)),
    }
}

pub(crate) fn icon_for(kind: EventKind) -> &'static str {
    match kind {
        EventKind::DropClaimed => "🏆",
        EventKind::CampaignFinished => "🏁",
        EventKind::DropReady | EventKind::CampaignReady => "🎁",
        EventKind::DropProgress => "⏳",
        EventKind::CampaignSetAside | EventKind::CampaignRetried => "⏸️",
        EventKind::PredictionPlaced => "🎲",
        EventKind::PredictionResult => "🎯",
        EventKind::BettingStopped => "🛑",
        EventKind::StreamOnline => "🟢",
        EventKind::StreamOffline => "⚫",
        EventKind::SessionExpired => "🔑",
        EventKind::Error => "⚠️",
        EventKind::UpdateAvailable | EventKind::VersionUpdated => "🆕",
        EventKind::LevelUp => "⭐",
        EventKind::RewardClaimed => "🎁",
        _ => "🔔",
    }
}

// ! Several accounts can each notice the same channel going online or offline at nearly the same
// time: `kit::Notifier::notify` merges notices sharing this key into one before sending it, and
// the desktop and the browser tell it once (`told_once`).
fn merge_group_key(event: &MinerEvent) -> Option<String> {
    merges(event.kind)
        .then_some(event.context.channel.as_deref())
        .flatten()
        .map(|channel| group_key(event.kind, channel))
}

fn merges(kind: EventKind) -> bool {
    matches!(kind, EventKind::StreamOnline | EventKind::StreamOffline)
}

fn group_key(kind: EventKind, channel: &str) -> String {
    format!("{}:{channel}", kind.as_str())
}

// ! The first sample's stream change as one more of the user's accounts tells it too: the next
// sample's account, the app's test account where the page names no other.
fn merged_sample(
    key: &str,
    voice: &Voice,
    request: &NotificationPreviewRequest,
    recent: &Recent,
) -> Option<Notice> {
    let mut samples = request.samples();
    let first = samples.next()?;
    let event = preview_event(key, voice.language, first, recent);

    if !merges(event.kind) {
        return None;
    }

    let kind = event.kind;
    let channel = event
        .context
        .channel
        .clone()
        .or_else(|| event.context.channel_name.clone())
        .unwrap_or_default();
    let other = samples
        .filter_map(|sample| sample.account_name.clone())
        .find(|name| first.account_name.as_ref() != Some(name))
        .unwrap_or_else(|| i18n::text(voice.language, "notify_test_account", &[]));
    let mut notice = formatted(event, voice, &request.format);

    notice
        .group_key
        .get_or_insert_with(|| group_key(kind, &channel));
    notice.merged.push(kit::MergedAccount {
        id: String::new(),
        login: other,
    });

    Some(notice)
}

// ! What the desktop and the browser told lately, each event shown on its own there.
pub fn told_lately() -> kit::Recent {
    kit::Recent::new(BRAND.merge_horizon)
}

// ! `false` for a stream change another account already told within the merge horizon.
pub fn told_once(told: &mut kit::Recent, event: &MinerEvent) -> bool {
    merge_group_key(event).is_none_or(|key| told.first(&key))
}

fn notice_of(event: MinerEvent, voice: &Voice, lead: Option<String>, layout: Layout) -> Notice {
    let language = voice.language;
    let context = &event.context;
    let group_key = merge_group_key(&event);
    // ! A chat mention's detail is the chatter's own words: quoted as typed, never as markdown.
    let (detail, quote) = match event.kind {
        EventKind::ChatMention => (None, event.detail.clone()),
        _ => (event.detail.clone(), None),
    };

    Notice {
        label: i18n::event_label(language, &event),
        color: color_for(event.kind),
        context: Context {
            account_name: context
                .account_nickname
                .clone()
                .or_else(|| context.account_name.clone()),
            account_avatar: context.account_avatar.clone(),
            account_chosen_avatar: context.account_chosen_avatar.clone(),
            channel: context.channel.clone(),
            channel_name: context.channel_name.clone(),
            category: context.category.clone(),
            category_slug: context.category_slug.clone(),
            avatar: context.avatar.clone(),
            art: context.art.clone(),
            reward: context.reward.clone(),
            fact: context
                .ends_at
                .filter(|_| matches!(event.kind, EventKind::DropReady | EventKind::CampaignReady))
                .map(|at| kit::Fact {
                    name: i18n::text(language, "notify_campaign_ends", &[]),
                    value: voice.moments.write(language, at),
                }),
        },
        title: event.title.clone(),
        detail,
        quote,
        at: event.at,
        account_id: event.account_id.clone(),
        account_login: event.account_login.clone(),
        language,
        lead,
        page_url: link(&event, language),
        event: serde_json::to_value(&event).unwrap_or_default(),
        layout,
        group_key,
        merged: Vec::new(),
        mentions: Vec::new(),
    }
}

// ! The test notice: every name and picture in it is a sample, under a fixed
// title, its event in bold first.
pub(crate) fn sample_in(language: &'static str) -> Notice {
    let event = sample_event(language);
    let lead = i18n::event_text(language, &event);

    let voice = Voice {
        language,
        moments: GlobalSettings::default().moments(),
    };

    notice_of(event, &voice, Some(lead), Layout::Full)
}

fn sample_event(language: &'static str) -> MinerEvent {
    let name = |key: &str| i18n::text(language, key, &[]);
    let logo = || Some(kit::TEST_PICTURE_URL.to_owned());

    MinerEvent::new(
        "",
        "miner",
        EventKind::DropClaimed,
        i18n::text(language, "notify_test_title", &[]),
    )
    .detail(i18n::text(language, "notify_test_detail", &[]))
    .context(EventContext {
        account_name: Some(name("notify_test_account")),
        account_avatar: logo(),
        channel_name: Some(name("notify_test_streamer")),
        avatar: logo(),
        campaign_name: Some(name("notify_test_campaign")),
        category: Some(name("notify_test_category")),
        art: logo(),
        drop_name: Some(name("notify_test_drop")),
        reward: logo(),
        ..EventContext::default()
    })
}

// ! Each account's own latest event of a kind the preview shows, by account id: the preview tells
// it again rather than a made-up one.
pub type Recent = HashMap<String, HashMap<EventKind, MinerEvent>>;

// ! The kinds the preview shows, the ones whose latest event `Recent` holds.
pub fn preview_kinds() -> Vec<EventKind> {
    let mut kinds: Vec<EventKind> = EVENTS
        .iter()
        .map(|(key, _)| sample_for(key, i18n::FALLBACK, &NotificationSample::default()).kind)
        .collect();

    kinds.sort_by_key(|kind| kind.as_str());
    kinds.dedup();

    kinds
}

// ! A sample's event of that kind: the account's own latest one where the miner keeps it, else
// one built from what the page knows of the account, each name it lacks the app's test name.
fn preview_event(
    key: &str,
    language: &'static str,
    sample: &NotificationSample,
    recent: &Recent,
) -> MinerEvent {
    let built = sample_for(key, language, sample);

    sample
        .account_id
        .as_deref()
        .and_then(|id| recent.get(id)?.get(&built.kind))
        .map(|event| named(event.clone(), sample))
        .unwrap_or(built)
}

const RESULTS: [BetResult; 3] = [BetResult::Win, BetResult::Lose, BetResult::Refund];

// ! One per sample; a bet's result shows won, lost and refunded, whatever the last ones were.
fn preview_events(
    key: &str,
    language: &'static str,
    request: &NotificationPreviewRequest,
    recent: &Recent,
) -> Vec<MinerEvent> {
    let samples: Vec<_> = request.samples().collect();

    if key != "prediction_result" {
        return samples
            .into_iter()
            .map(|sample| preview_event(key, language, sample, recent))
            .collect();
    }

    (0..samples.len().max(RESULTS.len()))
        .map(|index| {
            let sample = samples[index % samples.len()];
            let result = RESULTS[index % RESULTS.len()];
            let latest = preview_event(key, language, sample, recent);

            if latest.context.bet_result == Some(result) {
                latest
            } else {
                ended(sample_for(key, language, sample), result)
            }
        })
        .collect()
}

// ! The sample's bet, which won, with another result.
fn ended(mut event: MinerEvent, result: BetResult) -> MinerEvent {
    let context = &mut event.context;

    context.bet_result = Some(result);

    if result != BetResult::Win {
        context.points_won = Some(0);
    }

    event
}

// ! The Journal keeps no name nor picture (`MinerEvent::stored`): the page's own for the account,
// as a built sample takes them, and for the channel where it is the sample's.
fn named(mut event: MinerEvent, sample: &NotificationSample) -> MinerEvent {
    let context = &mut event.context;

    context.account_name = sample.account_name.clone();
    context.account_avatar = sample
        .account_avatar
        .clone()
        .or_else(|| Some(kit::TEST_PICTURE_URL.to_owned()));
    context.account_chosen_avatar = sample.account_chosen_avatar.clone();

    if context.channel.is_some() && context.channel == sample.channel {
        context.channel_name = sample.channel_name.clone();
        context.avatar = sample.avatar.clone();
    }

    event
}

// ! A preview's event of that kind, named after the user's own account,
// channel and campaign where the page knows them, with what the miner's own
// events of that kind carry and the counts the page asks for.
fn sample_for(key: &str, language: &'static str, sample: &NotificationSample) -> MinerEvent {
    let name = |key: &str| Some(i18n::text(language, key, &[]));
    let logo = || Some(kit::TEST_PICTURE_URL.to_owned());
    let account = EventContext {
        account_name: sample
            .account_name
            .clone()
            .or_else(|| name("notify_test_account")),
        account_avatar: sample.account_avatar.clone().or_else(logo),
        account_chosen_avatar: sample.account_chosen_avatar.clone(),
        ..EventContext::default()
    };
    let channel = EventContext {
        channel: sample.channel.clone(),
        channel_name: sample
            .channel_name
            .clone()
            .or_else(|| name("notify_test_streamer")),
        avatar: sample.avatar.clone().or_else(logo),
        ..account.clone()
    };
    let category = sample
        .category
        .clone()
        .or_else(|| name("notify_test_category"));
    let category_slug = sample
        .category_slug
        .clone()
        .or_else(|| category.as_deref().map(miner_kit::text::category_slug));
    let drops = EventContext {
        campaign_name: sample
            .campaign
            .clone()
            .or_else(|| name("notify_test_campaign")),
        page: category_slug
            .as_ref()
            .map(|slug| format!("{}{slug}", crate::domain::GAME_PAGES)),
        category,
        category_slug,
        art: sample.art.clone().or_else(logo),
        drop_name: sample.drop.clone().or_else(|| name("notify_test_drop")),
        drop_id: Some(String::new()),
        reward: sample.reward.clone().or_else(logo),
        ..channel.clone()
    };
    let minutes = sample.minutes.unwrap_or(SAMPLE_MINUTES);
    let required = sample.required.unwrap_or(SAMPLE_REQUIRED).max(minutes);
    let points = sample.points.map_or(SAMPLE_POINTS, i64::from);
    let balance = sample.balance.map_or(SAMPLE_BALANCE, i64::from);
    let stake = points * SAMPLE_STAKE_FACTOR;
    let bet = EventContext {
        outcome: sample
            .outcome
            .clone()
            .or_else(|| name("notify_test_outcome")),
        odds: Some(SAMPLE_ODDS),
        ..channel.clone()
    };
    let (kind, context) = match key {
        "drop_claimed" => (EventKind::DropClaimed, drops),
        "drop_ready" => (
            EventKind::DropReady,
            EventContext {
                count: Some(1),
                ends_at: Timestamp::now()
                    .checked_add(SAMPLE_CLAIM_HOURS.hours())
                    .ok(),
                channel: None,
                channel_name: None,
                avatar: None,
                ..drops
            },
        ),
        "drop_progress" => (
            EventKind::DropProgress,
            EventContext {
                current: Some(minutes),
                required: Some(required),
                ..drops
            },
        ),
        "campaign_set_aside" => (
            EventKind::CampaignSetAside,
            EventContext {
                required: Some(required),
                set_aside_until: Timestamp::now().checked_add(1.hour()).ok(),
                ..drops
            },
        ),
        "drop_unlinked" => (EventKind::DropUnlinked, drops),
        "campaign_unlinked" => (
            EventKind::CampaignUnlinked,
            EventContext {
                farm_row: Some(FarmRowKind::PriorityCategories),
                drop_name: None,
                drop_id: None,
                reward: None,
                ..drops
            },
        ),
        "prediction_placed" => (
            EventKind::PredictionPlaced,
            EventContext {
                points: Some(stake),
                ..bet
            },
        ),
        "prediction_result" => (
            EventKind::PredictionResult,
            EventContext {
                bet_result: Some(BetResult::Win),
                points_won: Some((stake as f64 * SAMPLE_ODDS) as i64),
                staked: Some(stake),
                balance: Some(balance),
                ..bet
            },
        ),
        "betting_stopped" => (
            EventKind::BettingStopped,
            EventContext {
                points: Some(stake * 10),
                ..channel
            },
        ),
        "stream_online" => (EventKind::StreamOnline, channel),
        "stream_offline" => (EventKind::StreamOffline, channel),
        "update_available" => (
            EventKind::UpdateAvailable,
            EventContext {
                version: Some(next_version()),
                ..EventContext::default()
            },
        ),
        "errors" => (
            EventKind::Error,
            EventContext {
                status: Some(SAMPLE_REFUSAL.to_owned()),
                ..drops
            },
        ),
        "level_up" => (
            EventKind::LevelUp,
            EventContext {
                level: Some(SAMPLE_LEVEL),
                previous_level: Some(SAMPLE_LEVEL - 1),
                ..account
            },
        ),
        "reward_claimed" => (
            EventKind::RewardClaimed,
            EventContext {
                challenge_name: name("notify_test_challenge"),
                reward: sample.reward.clone().or_else(logo),
                reward_name: name("notify_test_drop"),
                ..account
            },
        ),
        _ => (EventKind::SessionExpired, account),
    };

    MinerEvent::new("", "", kind, i18n::kind_label(language, kind)).context(context)
}

const SAMPLE_MINUTES: u32 = 60;
const SAMPLE_CLAIM_HOURS: i64 = 72;
const SAMPLE_REQUIRED: u32 = 120;
const SAMPLE_POINTS: i64 = 50;
const SAMPLE_BALANCE: i64 = 12_340;
const SAMPLE_STAKE_FACTOR: i64 = 10;
const SAMPLE_ODDS: f64 = 1.85;
const SAMPLE_LEVEL: u32 = 12;
const SAMPLE_REFUSAL: &str = "403";

// ! The preview's new version: the next minor one after the running one.
fn next_version() -> String {
    semver::Version::parse(crate::VERSION)
        .map(|version| semver::Version::new(version.major, version.minor + 1, 0).to_string())
        .unwrap_or_else(|_| crate::VERSION.to_owned())
}

pub fn localized(mut event: MinerEvent, language: &str) -> MinerEvent {
    event.title = i18n::notice_text(language, &event, None)
        .unwrap_or_else(|| i18n::event_text(language, &event));
    event.detail = i18n::event_detail(language, &event);

    event
}

pub(crate) fn redacted(mut event: MinerEvent) -> MinerEvent {
    event.title = crate::logs::redact(&event.title).into_owned();
    event.detail = event
        .detail
        .as_deref()
        .map(|detail| crate::logs::redact(detail).into_owned());

    event
}

// ! The dark theme's tokens (`ui/src/theme-tokens.css`): `--primary`,
// `--info-emphasis`, `--destructive`, `--secondary`, `--warning-emphasis`,
// `--muted-foreground`.
pub(crate) fn color_for(kind: EventKind) -> u32 {
    match kind {
        EventKind::DropClaimed
        | EventKind::CampaignFinished
        | EventKind::DropReady
        | EventKind::CampaignReady => 0x53fc18,
        EventKind::PointsEarned
        | EventKind::StreamOnline
        | EventKind::PredictionPlaced
        | EventKind::ChatMention => 0x2b9bff,
        EventKind::Error | EventKind::SessionExpired => 0xff4d6d,
        EventKind::StreamOffline => 0x3a3d43,
        EventKind::MilestoneReached
        | EventKind::DropUnlinked
        | EventKind::CampaignUnlinked
        | EventKind::PredictionResult
        | EventKind::BettingStopped => 0xffb31a,
        _ => 0xa9adb5,
    }
}
