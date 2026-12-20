use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use jiff::{Timestamp, ToSpan};
use miner_kit::notifications::format::{
    percent, variables as var, Line, Segment, Topic, CHANNEL_MARK,
};
use miner_kit::notifications::{
    self as kit, Brand, Context, DropMilestones, Kinds, Layout, Notice, NotificationFormat,
    NotificationMode, NotificationPreviewEntry, NotificationPreviewRequest, NotificationSample,
    Targets,
};
use miner_kit::sync::{read_locked, write_locked};
use miner_kit::updates;

pub use miner_kit::notifications::{NotificationTarget, NotificationTestRequest};

use crate::api::{InstallKind, NotificationTest};
use crate::config::{FarmRowKind, NotificationEvents, NotificationSettings};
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
        "/raw/HEAD/src-tauri/icons/128x128.png"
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
pub const EVENTS: [(&str, Topic); 14] = [
    ("drop_claimed", Topic::Drops),
    ("drop_progress", Topic::Drops),
    ("campaign_set_aside", Topic::Drops),
    ("drop_unlinked", Topic::Drops),
    ("campaign_unlinked", Topic::Drops),
    ("prediction_placed", Topic::Points),
    ("prediction_result", Topic::Points),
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
        EventKind::DropProgress => Some("drop_progress"),
        EventKind::CampaignSetAside | EventKind::CampaignRetried => Some("campaign_set_aside"),
        EventKind::DropUnlinked => Some("drop_unlinked"),
        EventKind::CampaignUnlinked => Some("campaign_unlinked"),
        EventKind::PredictionPlaced => Some("prediction_placed"),
        EventKind::PredictionResult => Some("prediction_result"),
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
pub fn browser_notice(event: MinerEvent, language: &str) -> kit::BrowserNotice {
    let tag = format!("event-{}", event.id);

    kit::BrowserNotice::of(&BRAND, &notice(event, language), tag)
}

fn targets(settings: &NotificationSettings) -> Targets {
    Targets {
        discord: settings.discord.clone(),
        telegram: settings.telegram.clone(),
        webhook: settings.webhook.clone(),
    }
}

struct Choice {
    events: NotificationEvents,
    format: NotificationFormat,
    milestones: DropMilestones,
    muted: Vec<String>,
    language: String,
}

impl Choice {
    fn of(settings: NotificationSettings, language: &str) -> Self {
        Self {
            events: settings.events,
            format: settings.format,
            milestones: settings.drop_milestones,
            muted: settings.muted_accounts,
            language: language.to_owned(),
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
        settings: NotificationSettings,
        language: &str,
        requests: RequestLog,
        install_kind: InstallKind,
    ) -> Result<Self> {
        let sender = kit::Notifier::new(
            &crate::app(install_kind),
            &BRAND,
            KINDS,
            requests,
            targets(&settings),
        )?;

        Ok(Self {
            sender,
            choice: Arc::new(RwLock::new(Choice::of(settings, language))),
        })
    }

    pub fn update(&self, settings: NotificationSettings, language: &str) {
        self.sender.update(targets(&settings));
        *write_locked(&self.choice) = Choice::of(settings, language);
    }

    fn language(&self) -> &'static str {
        i18n::resolve(&read_locked(&self.choice).language)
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

            formatted(event, i18n::resolve(&choice.language), &choice.format)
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
        EVENTS
            .iter()
            .map(|(key, topic)| {
                let problem = request
                    .format
                    .templates
                    .get(*key)
                    .filter(|template| !template.trim().is_empty())
                    .and_then(|template| kit::format::check(template, topic.variables()).err());
                let mut previews: Vec<_> = request
                    .samples()
                    .map(|sample| {
                        let event = preview_event(key, language, sample, recent);

                        self.sender.preview(
                            &formatted(event, language, &request.format),
                            request.identity,
                        )
                    })
                    .collect();

                if let Some(notice) = merged_sample(key, language, request, recent) {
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

    pub async fn test_adhoc(&self, request: NotificationTestRequest) -> NotificationTest {
        let target = request.target();
        let problem = self
            .sender
            .test(request, sample_in(self.language()))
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
pub fn notice(event: MinerEvent, language: &str) -> Notice {
    let language = i18n::resolve(language);

    notice_of(
        redacted(localized(event, language)),
        language,
        None,
        Layout::Full,
    )
}

// ! The event as Discord and Telegram get it: in full, as the compact line,
// or as the user's own line for its kind.
fn formatted(event: MinerEvent, language: &'static str, format: &NotificationFormat) -> Notice {
    // ! Read before the title becomes the sentence: the line links its channel where it stands.
    let sentence = i18n::notice_text(language, &event, Some(CHANNEL_MARK))
        .unwrap_or_else(|| i18n::event_text(language, &event));
    let sentence = crate::logs::redact(&sentence).into_owned();
    let event = redacted(localized(event, language));
    let layout = layout(&event, language, format, &sentence);

    notice_of(event, language, None, layout)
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
        .filter(|line| {
            line.0.iter().any(|segment| match segment {
                Segment::Text(text) => !text.trim().is_empty(),
                Segment::Channel => channel,
                Segment::Open(_) | Segment::Close(_) => false,
            })
        })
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
        "drop_progress" => "notify_default_drop_progress",
        "campaign_set_aside" => "notify_default_campaign_set_aside",
        "drop_unlinked" => "notify_default_drop_unlinked",
        "campaign_unlinked" => "notify_default_campaign_unlinked",
        "prediction_placed" => "notify_default_prediction_placed",
        "prediction_result" => "notify_default_prediction_result",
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
        EventKind::PredictionPlaced => context.points,
        EventKind::PredictionResult => match context.bet_result? {
            BetResult::Win => context.points_won,
            BetResult::Lose | BetResult::Refund => context.staked,
        },
        _ => None,
    }
}

fn value(event: &MinerEvent, language: &str, name: &str) -> Option<String> {
    let context = &event.context;
    let count = |value: i64| i18n::number(language, value);

    match name {
        var::ACCOUNT => context
            .account_name
            .clone()
            .or_else(|| Some(event.account_login.clone()))
            .filter(|name| !name.is_empty()),
        var::CHANNEL => context.channel.clone().filter(|login| !login.is_empty()),
        var::EVENT => Some(i18n::kind_label(language, event.kind)),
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
        EventKind::DropProgress => "⏳",
        EventKind::CampaignSetAside | EventKind::CampaignRetried => "⏸️",
        EventKind::PredictionPlaced => "🎲",
        EventKind::PredictionResult => "🎯",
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
    language: &'static str,
    request: &NotificationPreviewRequest,
    recent: &Recent,
) -> Option<Notice> {
    let mut samples = request.samples();
    let first = samples.next()?;
    let event = preview_event(key, language, first, recent);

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
        .unwrap_or_else(|| i18n::text(language, "notify_test_account", &[]));
    let mut notice = formatted(event, language, &request.format);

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

fn notice_of(
    event: MinerEvent,
    language: &'static str,
    lead: Option<String>,
    layout: Layout,
) -> Notice {
    let context = &event.context;
    let group_key = merge_group_key(&event);
    // ! A chat mention's detail is the chatter's own words: quoted as typed, never as markdown.
    let (detail, quote) = match event.kind {
        EventKind::ChatMention => (None, event.detail.clone()),
        _ => (event.detail.clone(), None),
    };

    Notice {
        label: i18n::kind_label(language, event.kind),
        color: color_for(event.kind),
        context: Context {
            account_name: context.account_name.clone(),
            account_avatar: context.account_avatar.clone(),
            channel: context.channel.clone(),
            channel_name: context.channel_name.clone(),
            category: context.category.clone(),
            category_slug: context.category_slug.clone(),
            avatar: context.avatar.clone(),
            art: context.art.clone(),
            reward: context.reward.clone(),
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
    }
}

// ! The test notice: every name and picture in it is a sample, under a fixed
// title, its event in bold first.
pub(crate) fn sample_in(language: &'static str) -> Notice {
    let event = sample_event(language);
    let lead = i18n::event_text(language, &event);

    notice_of(event, language, Some(lead), Layout::Full)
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

// ! The Journal keeps no name nor picture (`MinerEvent::stored`): the page's own for the account,
// as a built sample takes them, and for the channel where it is the sample's.
fn named(mut event: MinerEvent, sample: &NotificationSample) -> MinerEvent {
    let context = &mut event.context;

    context.account_name = sample.account_name.clone();
    context.account_avatar = sample
        .account_avatar
        .clone()
        .or_else(|| Some(kit::TEST_PICTURE_URL.to_owned()));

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
    let (kind, context) = match key {
        "drop_claimed" => (EventKind::DropClaimed, drops),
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
                points: Some(points * SAMPLE_STAKE_FACTOR),
                outcome: sample
                    .outcome
                    .clone()
                    .or_else(|| name("notify_test_outcome")),
                ..channel
            },
        ),
        "prediction_result" => (
            EventKind::PredictionResult,
            EventContext {
                bet_result: Some(BetResult::Win),
                points_won: Some(points * SAMPLE_STAKE_FACTOR * 2),
                staked: Some(points * SAMPLE_STAKE_FACTOR),
                balance: Some(balance),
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
const SAMPLE_REQUIRED: u32 = 120;
const SAMPLE_POINTS: i64 = 50;
const SAMPLE_BALANCE: i64 = 12_340;
const SAMPLE_STAKE_FACTOR: i64 = 10;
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
        EventKind::DropClaimed | EventKind::CampaignFinished => 0x53fc18,
        EventKind::PointsEarned
        | EventKind::StreamOnline
        | EventKind::PredictionPlaced
        | EventKind::ChatMention => 0x2b9bff,
        EventKind::Error | EventKind::SessionExpired => 0xff4d6d,
        EventKind::StreamOffline => 0x3a3d43,
        EventKind::MilestoneReached
        | EventKind::DropUnlinked
        | EventKind::CampaignUnlinked
        | EventKind::PredictionResult => 0xffb31a,
        _ => 0xa9adb5,
    }
}
