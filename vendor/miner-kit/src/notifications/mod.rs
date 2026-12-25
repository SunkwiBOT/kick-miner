// ! The notifications an app sends to Discord, Telegram and a webhook of its
// user's, from one queue per target, on the desktop (feature `notify-rust`)
// and in the dashboard's browser (`BrowserNotice`). The app turns its own
// events into `Notice`s and decides which ones are wanted.

mod browser;
mod clip;
#[cfg(feature = "notify-rust")]
pub mod desktop;
mod discord;
pub mod format;
mod images;
mod merge;
mod queue;
mod telegram;
mod webhook;

pub use browser::BrowserNotice;
pub use discord::{Embed, EmbedAuthor, EmbedField, EmbedFooter, EmbedMedia};
pub use format::{
    DropMilestones, Line, Mark, Mention, MilestoneStep, NotificationFormat, NotificationMode,
    Style, TemplateProblem, Topic,
};
pub use images::ImageCache;
pub use merge::Recent;
pub use telegram::TelegramMessage;

use std::borrow::Cow;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock, RwLock};
use std::time::Duration;

use jiff::Timestamp;
use reqwest::header::RETRY_AFTER;
use reqwest::{Response, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::local_api::webhooks::PublicOnlyResolver;
use crate::requests::{RequestKind, RequestLog};
use crate::sync::{read_locked, write_locked};
use crate::App;
use queue::Queues;

// ! A test notice's pictures point here: the app's logo, sent as a file.
pub const TEST_PICTURE_URL: &str = "test://logo.png";
const TEST_SCHEME: &str = "test://";
const TEST_PICTURE_NAME: &str = "logo.png";
// ! How a message names the file sent with it; the preview shows the app's logo there.
pub const ATTACHMENT_SCHEME: &str = "attachment://";

const TIMEOUT: Duration = Duration::from_secs(15);
// ! Under the interface's own request timeout (30 s).
const TEST_WAIT: Duration = Duration::from_secs(20);

pub(crate) struct Endpoints {
    pub discord: Vec<String>,
    pub telegram: String,
}

impl Endpoints {
    fn official() -> Self {
        Self {
            discord: vec![
                "https://discord.com/api/webhooks/".to_owned(),
                "https://discordapp.com/api/webhooks/".to_owned(),
            ],
            telegram: "https://api.telegram.org".to_owned(),
        }
    }
}

// ! The platform a notification speaks about and the app's own words: its
// links, the CDN its pictures may come from, its translations, its log
// redaction and its logo.
pub struct Brand {
    pub platform: &'static str,
    pub channel_url: &'static str,
    pub category_url: &'static str,
    pub search_url: &'static str,
    pub cdn_hosts: &'static [&'static str],
    pub logo: &'static [u8],
    // ! The same logo at a public address, the picture of a message under the app's name.
    pub logo_url: &'static str,
    // ! The app's product site, which a Discord message names and links in its title.
    pub site_url: &'static str,
    pub normalize_login: fn(&str) -> Option<String>,
    pub text: fn(&str, &str, &[(&str, &str)]) -> String,
    pub redact: fn(&str) -> Cow<'_, str>,
    // ! The longest gap between two accounts of the app noticing the same change: a notice
    // carrying a `group_key` already told within it repeats the first one, and is dropped.
    pub merge_horizon: Duration,
}

// ! The app's request kinds the notifications are recorded under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kinds<K> {
    pub discord: K,
    pub telegram: K,
    pub webhook: K,
    pub picture: K,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NotificationTarget {
    Discord,
    Telegram,
    Webhook,
}

impl NotificationTarget {
    pub const ALL: [Self; 3] = [Self::Discord, Self::Telegram, Self::Webhook];

    pub fn name(self) -> &'static str {
        match self {
            Self::Discord => "Discord",
            Self::Telegram => "Telegram",
            Self::Webhook => "webhook",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "DiscordSettingsType"))]
#[serde(default)]
pub struct DiscordSettings {
    pub enabled: bool,
    pub webhook_url: String,
    // ! Each message under its account's name and picture, the webhook itself never changed.
    pub identity: bool,
}

impl Default for DiscordSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            webhook_url: String::new(),
            identity: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "TelegramSettingsType"))]
#[serde(default)]
pub struct TelegramSettings {
    pub enabled: bool,
    pub bot_token: String,
    pub chat_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "WebhookSettingsType"))]
#[serde(default)]
pub struct WebhookSettings {
    pub enabled: bool,
    pub url: String,
    pub authorization: String,
    // ! Read only on a public dashboard: a local network address is refused there unless this is on.
    pub allow_local: bool,
}

// ! Where notifications go, as the user saved it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Targets {
    pub discord: DiscordSettings,
    pub telegram: TelegramSettings,
    pub webhook: WebhookSettings,
}

impl Targets {
    fn enabled(&self, target: NotificationTarget) -> bool {
        match target {
            NotificationTarget::Discord => {
                self.discord.enabled && !self.discord.webhook_url.trim().is_empty()
            }
            NotificationTarget::Telegram => {
                self.telegram.enabled && !self.telegram.bot_token.trim().is_empty()
            }
            NotificationTarget::Webhook => {
                self.webhook.enabled && !self.webhook.url.trim().is_empty()
            }
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "NotificationTestRequestType")
)]
#[serde(
    tag = "target",
    rename_all = "SCREAMING_SNAKE_CASE",
    deny_unknown_fields
)]
pub enum NotificationTestRequest {
    Discord {
        webhook_url: String,
        #[serde(default)]
        identity: bool,
    },
    Telegram {
        bot_token: String,
        chat_id: String,
    },
    Webhook {
        url: String,
        authorization: String,
        #[serde(default)]
        allow_local: bool,
    },
}

impl NotificationTestRequest {
    pub fn target(&self) -> NotificationTarget {
        match self {
            Self::Discord { .. } => NotificationTarget::Discord,
            Self::Telegram { .. } => NotificationTarget::Telegram,
            Self::Webhook { .. } => NotificationTarget::Webhook,
        }
    }
}

// ! A webhook URL, a bot token or a chat id stays out of `{:?}`: the same
// redaction rule as every other secret in the interface.
impl std::fmt::Debug for NotificationTestRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NotificationTestRequest")
            .field("target", &self.target())
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    #[error("notification error: {0}")]
    Failed(String),
    #[error("network error: {0}")]
    Network(&'static str),
    #[error("webhook URL points to a local network address, refused on a public dashboard unless local network addresses are allowed")]
    LocalAddress,
}

impl Error {
    fn failed(message: impl Into<String>) -> Self {
        Self::Failed(message.into())
    }
}

// ! Never keeps the URL: a webhook's or a bot's address holds its secret.
impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        Self::Network(if error.is_timeout() {
            "timed out"
        } else if error.is_connect() {
            "connection failed"
        } else {
            "request failed"
        })
    }
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

// ! The pictures and places an event names: its channel, its category,
// the account it is about.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Context {
    pub account_name: Option<String>,
    pub account_avatar: Option<String>,
    pub channel: Option<String>,
    pub channel_name: Option<String>,
    pub category: Option<String>,
    pub category_slug: Option<String>,
    pub avatar: Option<String>,
    pub art: Option<String>,
    pub reward: Option<String>,
    // ! One more thing to know, on its own line or field: until when a Drop can be claimed.
    pub fact: Option<Fact>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fact {
    pub name: String,
    pub value: String,
}

// ! An app's event, in the language it is sent in.
#[derive(Debug, Clone)]
pub struct Notice {
    pub title: String,
    pub detail: Option<String>,
    // ! What another person wrote (a chat message): shown as typed in a code block, so no
    // character of it can format, link or end the app's own text.
    pub quote: Option<String>,
    // ! The event's kind, named, and its colour on Discord.
    pub label: String,
    pub color: u32,
    pub at: Timestamp,
    pub account_id: String,
    pub account_login: String,
    pub context: Context,
    pub language: &'static str,
    // ! Shown first in the body, bold where the channel can: the test's event, under its fixed title.
    pub lead: Option<String>,
    // ! The app's own event, sent as it is by the webhook.
    pub event: Value,
    pub layout: Layout,
    // ! The event's page on the product site (a drop's game, a badge, a reward
    // campaign), when it is about one: the title's own link, on Discord and
    // Telegram alike.
    pub page_url: Option<String>,
    // ! Set only for an event several accounts can produce alike for the same
    // channel (a stream going online or offline): another notice that shares
    // this key, queued within `MERGE_WINDOW` of this one, is folded into it
    // instead of sent on its own, under one account count.
    pub group_key: Option<String>,
    // ! Every other account this notice came to speak for, beyond its own
    // `account_id`/`account_login`: only non-empty once merging combined
    // several notices that shared a `group_key`.
    pub merged: Vec<MergedAccount>,
    // ! Whom the user's own line called before merging gave the notice its own sentence.
    pub mentions: Vec<Mention>,
}

// ! A merged notice's own account, beyond its first (`Notice::account_id`):
// kept whole so the webhook's JSON can list every account by id and login.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "MergedAccountType"))]
pub struct MergedAccount {
    pub id: String,
    pub login: String,
}

// ! How Discord and Telegram write a notice: the full message, or the line
// the user chose, its picture beside it only when asked. The webhook and the
// desktop always get the whole event.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Layout {
    #[default]
    Full,
    Line {
        line: Line,
        image: bool,
    },
}

// ! A notice as each target shows it, for the settings page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "NotificationPreviewType")
)]
pub struct NotificationPreview {
    // ! Discord names a webhook's message after the account or the app; no picture is the app's.
    pub username: String,
    // ! Telegram's bot always speaks as the app.
    pub app_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub avatar: Option<String>,
    // ! The mentions Discord pings, above the embed.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub content: Option<String>,
    pub discord: Embed,
    pub telegram: TelegramMessage,
}

// ! One event of the preview: the variables its line may use, its default line in the
// notifications' language, what is wrong with the template typed for it, and how it reads for
// each sample asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "NotificationPreviewEntryType")
)]
pub struct NotificationPreviewEntry {
    pub event: String,
    pub variables: Vec<String>,
    pub default_template: String,
    pub previews: Vec<NotificationPreview>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub problem: Option<TemplateProblem>,
}

// ! The preview reads this many samples at most.
pub const PREVIEW_SAMPLES_MAX: usize = 8;

// ! The settings as typed, not yet saved, and what the page knows of the
// user's accounts: the preview shows their own names and pictures, one
// preview per sample.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "NotificationPreviewRequestType")
)]
pub struct NotificationPreviewRequest {
    pub format: NotificationFormat,
    pub language: String,
    pub identity: bool,
    #[serde(default)]
    pub samples: Vec<NotificationSample>,
}

impl NotificationPreviewRequest {
    // ! At least one sample, the app's own test names where the page knows none.
    pub fn samples(&self) -> impl Iterator<Item = &NotificationSample> {
        static EMPTY: NotificationSample = NotificationSample::EMPTY;

        let samples = &self.samples[..self.samples.len().min(PREVIEW_SAMPLES_MAX)];

        samples.iter().chain(samples.is_empty().then_some(&EMPTY))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "NotificationSampleType")
)]
#[serde(default)]
pub struct NotificationSample {
    // ! The miner tells the account's own latest event of each kind again where it has one.
    #[cfg_attr(feature = "ts", ts(optional))]
    pub account_id: Option<String>,
    #[cfg_attr(feature = "ts", ts(optional))]
    pub account_name: Option<String>,
    #[cfg_attr(feature = "ts", ts(optional))]
    pub account_avatar: Option<String>,
    #[cfg_attr(feature = "ts", ts(optional))]
    pub channel: Option<String>,
    #[cfg_attr(feature = "ts", ts(optional))]
    pub channel_name: Option<String>,
    #[cfg_attr(feature = "ts", ts(optional))]
    pub avatar: Option<String>,
    #[cfg_attr(feature = "ts", ts(optional))]
    pub category: Option<String>,
    #[cfg_attr(feature = "ts", ts(optional))]
    pub category_slug: Option<String>,
    #[cfg_attr(feature = "ts", ts(optional))]
    pub art: Option<String>,
    #[cfg_attr(feature = "ts", ts(optional))]
    pub campaign: Option<String>,
    #[cfg_attr(feature = "ts", ts(optional))]
    pub drop: Option<String>,
    #[cfg_attr(feature = "ts", ts(optional))]
    pub reward: Option<String>,
    #[cfg_attr(feature = "ts", ts(optional))]
    pub minutes: Option<u32>,
    #[cfg_attr(feature = "ts", ts(optional))]
    pub required: Option<u32>,
    #[cfg_attr(feature = "ts", ts(optional))]
    pub points: Option<u32>,
    #[cfg_attr(feature = "ts", ts(optional))]
    pub balance: Option<u32>,
    #[cfg_attr(feature = "ts", ts(optional))]
    pub chatter: Option<String>,
    #[cfg_attr(feature = "ts", ts(optional))]
    pub message: Option<String>,
    #[cfg_attr(feature = "ts", ts(optional))]
    pub outcome: Option<String>,
}

impl NotificationSample {
    const EMPTY: Self = Self {
        account_id: None,
        account_name: None,
        account_avatar: None,
        channel: None,
        channel_name: None,
        avatar: None,
        category: None,
        category_slug: None,
        art: None,
        campaign: None,
        drop: None,
        reward: None,
        minutes: None,
        required: None,
        points: None,
        balance: None,
        chatter: None,
        message: None,
        outcome: None,
    };
}

// ! An account whose notifications are off sends none; a notice about no account always goes.
pub fn account_notified(muted: &[String], account_id: &str) -> bool {
    account_id.is_empty() || !muted.iter().any(|id| id == account_id)
}

impl Notice {
    // ! A merged notice speaks for several accounts: none of them names or signs it.
    pub fn account_name(&self) -> Option<&str> {
        if !self.merged.is_empty() {
            return None;
        }

        self.context
            .account_name
            .as_deref()
            .or(Some(self.account_login.as_str()))
            .filter(|name| !name.is_empty())
    }

    fn account(&self) -> Option<&str> {
        Some(self.account_id.as_str()).filter(|id| !id.is_empty())
    }

    // ! The line a target writes: one that shows no text once filled in (only variables the event
    // lacks) reads as the event's name instead, on every target.
    pub(crate) fn shown_line<'a>(&self, line: &'a Line) -> Cow<'a, Line> {
        let channel = channel_name(&self.context).is_some();

        if line.shows_text(channel) {
            Cow::Borrowed(line)
        } else {
            Cow::Owned(Line::sentence("", &self.title))
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Answer {
    pub status: StatusCode,
    pub retry_after: Option<Duration>,
    pub pause: Option<Duration>,
}

impl Answer {
    pub fn of(status: StatusCode) -> Self {
        Self {
            status,
            ..Self::default()
        }
    }
}

// ! A wait too long for a `Duration` stays "too long", never a panic.
pub(crate) fn seconds(text: &str) -> Option<Duration> {
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|seconds| seconds.is_finite() && *seconds >= 0.0)
        .map(|seconds| Duration::try_from_secs_f64(seconds).unwrap_or(Duration::MAX))
}

pub(crate) fn retry_after_header(response: &Response) -> Option<Duration> {
    response
        .headers()
        .get(RETRY_AFTER)
        .and_then(|value| value.to_str().ok())
        .and_then(seconds)
}

pub(crate) struct Shared<K: RequestKind> {
    client: reqwest::Client,
    // ! The webhook's client when private addresses are refused: no proxy
    // (it would resolve the name past the check) and the public-only resolver.
    public_only: reqwest::Client,
    public_dashboard: AtomicBool,
    targets: RwLock<Targets>,
    requests: RequestLog<K>,
    app: App,
    brand: &'static Brand,
    kinds: Kinds<K>,
    endpoints: Endpoints,
    queues: OnceLock<Queues>,
    merging: merge::Merging,
}

impl<K: RequestKind> Shared<K> {
    // ! The desktop app and a server on the user's own network reach a webhook there (Home
    // Assistant, n8n); a public dashboard only once the user allows it.
    pub(crate) fn private_webhooks_allowed(&self, allow_local: bool) -> bool {
        allow_local || !self.public_dashboard.load(Ordering::Relaxed)
    }

    pub(crate) fn enabled(&self, target: NotificationTarget) -> bool {
        read_locked(&self.targets).enabled(target)
    }

    pub(crate) async fn send(
        &self,
        target: NotificationTarget,
        notices: &[Notice],
    ) -> Result<Answer> {
        let targets = read_locked(&self.targets).clone();

        match target {
            NotificationTarget::Discord => discord::send(self, &targets.discord, notices).await,
            NotificationTarget::Telegram => {
                telegram::send(self, &targets.telegram, &notices[0]).await
            }
            NotificationTarget::Webhook => webhook::send(self, &targets.webhook, &notices[0]).await,
        }
    }

    pub(crate) fn picture<'a>(&self, context: &'a Context) -> Option<&'a str> {
        picture(self.brand, context)
    }

    pub(crate) fn cdn<'a>(&self, url: Option<&'a str>) -> Option<&'a str> {
        url.filter(|url| images::on_cdn(self.brand, url))
    }

    pub(crate) fn test_picture(&self, url: &str) -> Option<(&'static str, &'static [u8])> {
        test_picture(self.brand, url)
    }

    pub(crate) fn category_url(&self, context: &Context) -> Option<String> {
        category_url(self.brand, context)
    }

    pub(crate) fn channel_url(&self, context: &Context) -> Option<String> {
        channel_url(self.brand, context)
    }

    pub(crate) fn text(&self, language: &str, key: &str, args: &[(&str, &str)]) -> String {
        (self.brand.text)(language, key, args)
    }
}

pub struct Notifier<K: RequestKind> {
    shared: Arc<Shared<K>>,
}

impl<K: RequestKind> Clone for Notifier<K> {
    fn clone(&self) -> Self {
        Self {
            shared: self.shared.clone(),
        }
    }
}

impl<K: RequestKind> Notifier<K> {
    pub fn new(
        app: &App,
        brand: &'static Brand,
        kinds: Kinds<K>,
        requests: RequestLog<K>,
        targets: Targets,
    ) -> Result<Self> {
        Self::with_endpoints(app, brand, kinds, requests, targets, Endpoints::official())
    }

    pub(crate) fn with_endpoints(
        app: &App,
        brand: &'static Brand,
        kinds: Kinds<K>,
        requests: RequestLog<K>,
        targets: Targets,
        endpoints: Endpoints,
    ) -> Result<Self> {
        // ! A redirect would carry the message and its Authorization elsewhere: it is reported, not followed.
        let client = reqwest::Client::builder()
            .timeout(TIMEOUT)
            .redirect(reqwest::redirect::Policy::none())
            .user_agent(app.user_agent.as_str())
            .build()?;
        let public_only = reqwest::Client::builder()
            .timeout(TIMEOUT)
            .redirect(reqwest::redirect::Policy::none())
            .user_agent(app.user_agent.as_str())
            .no_proxy()
            .dns_resolver(Arc::new(PublicOnlyResolver))
            .build()?;

        Ok(Self {
            shared: Arc::new(Shared {
                client,
                public_only,
                public_dashboard: AtomicBool::new(false),
                targets: RwLock::new(targets),
                requests,
                app: app.clone(),
                brand,
                kinds,
                endpoints,
                queues: OnceLock::new(),
                merging: merge::Merging::new(brand.merge_horizon),
            }),
        })
    }

    // ! Told by the app's server when its dashboard has a public address: the webhook may then
    // reach the local network only with its own `allow_local`.
    pub fn set_public_dashboard(&self, public: bool) {
        self.shared
            .public_dashboard
            .store(public, Ordering::Relaxed);
    }

    pub fn public_dashboard(&self) -> bool {
        self.shared.public_dashboard.load(Ordering::Relaxed)
    }

    // ! A saved webhook the dashboard refuses is refused when saved, with its reason, instead of
    // failing at every message. Only an address written as an IP is known here: a name
    // resolving to the local network is refused when connecting.
    pub fn check_webhook(&self, settings: &WebhookSettings) -> Result<()> {
        if !settings.enabled || settings.url.trim().is_empty() {
            return Ok(());
        }

        match webhook::target(
            &settings.url,
            self.shared.private_webhooks_allowed(settings.allow_local),
        ) {
            Err(Error::LocalAddress) => Err(Error::LocalAddress),
            _ => Ok(()),
        }
    }

    pub fn update(&self, targets: Targets) {
        *write_locked(&self.shared.targets) = targets;
    }

    // ! Queued for every target the user turned on; a notice carrying a
    // `group_key` (set only for an event several accounts can produce alike,
    // for the same channel) waits instead, to join any other sharing it.
    pub fn notify(&self, notice: Notice) {
        match notice.group_key.clone() {
            Some(key) => merge::notify(&self.shared, key, notice),
            None => merge::push_now(&self.shared, notice),
        }
    }

    // ! Cheap, no network: run before the rate-limit gate so a malformed
    // webhook URL, bot token or address does not cost a test slot.
    pub fn validate(&self, request: &NotificationTestRequest) -> Result<()> {
        match request {
            NotificationTestRequest::Discord { webhook_url, .. } => {
                discord::validate_webhook_url(&self.shared, webhook_url.trim())
            }
            NotificationTestRequest::Telegram { bot_token, .. } => {
                telegram::validate_bot_token(bot_token.trim())
            }
            NotificationTestRequest::Webhook {
                url,
                authorization,
                allow_local,
            } => {
                webhook::target(url, self.shared.private_webhooks_allowed(*allow_local))
                    .map(drop)?;
                webhook::authorization(authorization).map(drop)
            }
        }
    }

    // ! Bypasses the queue and the saved settings: a direct, single
    // round-trip with the values typed in the form, never persisted or
    // logged, so the button works before the section is even saved.
    pub async fn test(&self, request: NotificationTestRequest, sample: Notice) -> Result<()> {
        let target = request.target();
        let outcome = tokio::time::timeout(TEST_WAIT, self.send_test(&request, &sample))
            .await
            .unwrap_or_else(|_| {
                Err(Error::failed(format!(
                    "{} did not answer in time",
                    target.name()
                )))
            });

        if let Err(error) = &outcome {
            tracing::warn!(?target, "notification test failed: {error}");
        }

        outcome
    }

    async fn send_test(&self, request: &NotificationTestRequest, notice: &Notice) -> Result<()> {
        let target = request.target();
        let answer = match request {
            NotificationTestRequest::Discord {
                webhook_url,
                identity,
            } => {
                discord::send(
                    &self.shared,
                    &DiscordSettings {
                        enabled: true,
                        webhook_url: webhook_url.clone(),
                        identity: *identity,
                    },
                    std::slice::from_ref(notice),
                )
                .await?
            }
            NotificationTestRequest::Telegram { bot_token, chat_id } => {
                telegram::send(
                    &self.shared,
                    &TelegramSettings {
                        enabled: true,
                        bot_token: bot_token.clone(),
                        chat_id: chat_id.clone(),
                    },
                    notice,
                )
                .await?
            }
            NotificationTestRequest::Webhook {
                url,
                authorization,
                allow_local,
            } => {
                webhook::send(
                    &self.shared,
                    &WebhookSettings {
                        enabled: true,
                        url: url.clone(),
                        authorization: authorization.clone(),
                        allow_local: *allow_local,
                    },
                    notice,
                )
                .await?
            }
        };

        if answer.status.is_success() {
            Ok(())
        } else {
            Err(Error::failed(format!(
                "{} answered {}",
                target.name(),
                answer.status.as_u16()
            )))
        }
    }

    // ! Built by the same code as the messages sent: a test picture reads as
    // the attachment the page draws with the app's logo, and so does the app's
    // own picture.
    pub fn preview(&self, notice: &Notice, identity: bool) -> NotificationPreview {
        let shared = &self.shared;
        // ! A merged notice reads as it is sent: its title counts its accounts.
        let finalized;
        let notice = if notice.merged.is_empty() {
            notice
        } else {
            finalized = merge::finalize(shared.brand, notice.clone());
            &finalized
        };
        let mut telegram = telegram::message(shared, notice);

        if let Some(photo) = telegram.photo.as_mut() {
            if let Some((name, _)) = shared.test_picture(photo) {
                *photo = format!("{ATTACHMENT_SCHEME}{name}");
            }
        }

        let author = discord::author(shared, Some(notice), identity);
        let mut discord = discord::embed(shared, notice, &mut None);

        if let Some(icon) = discord
            .author
            .as_mut()
            .and_then(|author| author.icon_url.as_mut())
            .filter(|url| url.as_str() == shared.brand.logo_url)
        {
            *icon = format!("{ATTACHMENT_SCHEME}{TEST_PICTURE_NAME}");
        }

        NotificationPreview {
            username: author.name,
            app_name: shared.app.name.to_owned(),
            avatar: author.avatar.filter(|url| url != shared.brand.logo_url),
            content: discord::content(std::slice::from_ref(notice)),
            discord,
            telegram,
        }
    }

    pub fn shutdown(&self) {
        merge::send_held(&self.shared);

        let Some(queues) = self.shared.queues.get() else {
            return;
        };

        let dropped = queues.shutdown();

        if dropped > 0 {
            tracing::warn!(
                "{dropped} {} dropped at shutdown",
                if dropped == 1 {
                    "notification"
                } else {
                    "notifications"
                }
            );
        }
    }
}

// ! The reward wins, then the channel's avatar, then the category's art.
pub fn picture<'a>(brand: &Brand, context: &'a Context) -> Option<&'a str> {
    let shown = |url: Option<&'a str>| {
        url.filter(|url| images::on_cdn(brand, url) || test_picture(brand, url).is_some())
    };

    shown(context.reward.as_deref())
        .or_else(|| shown(context.avatar.as_deref()))
        .or_else(|| shown(context.art.as_deref()))
}

pub(crate) fn test_picture(brand: &Brand, url: &str) -> Option<(&'static str, &'static [u8])> {
    (url.strip_prefix(TEST_SCHEME)? == TEST_PICTURE_NAME).then_some((TEST_PICTURE_NAME, brand.logo))
}

pub(crate) fn category_url(brand: &Brand, context: &Context) -> Option<String> {
    if context
        .art
        .as_deref()
        .is_some_and(|art| test_picture(brand, art).is_some())
    {
        return None;
    }

    if let Some(slug) = context
        .category_slug
        .as_deref()
        .filter(|slug| !slug.is_empty())
    {
        return Some(format!("{}{slug}", brand.category_url));
    }

    let category = context
        .category
        .as_deref()
        .filter(|category| !category.is_empty())?;
    let slug = crate::text::category_slug(category);

    Some(if slug.is_empty() {
        let term: String = url::form_urlencoded::byte_serialize(category.as_bytes()).collect();

        format!("{}{term}", brand.search_url)
    } else {
        format!("{}{slug}", brand.category_url)
    })
}

pub(crate) fn channel_url(brand: &Brand, context: &Context) -> Option<String> {
    let login = (brand.normalize_login)(context.channel.as_deref()?)?;

    Some(format!("{}{login}", brand.channel_url))
}

// ! How a Discord message names the app: its name, its version and its site, as
// « Twitch Miner • 2.0.0 · ttv-alerts.com ».
pub(crate) fn heading<K: RequestKind>(shared: &Shared<K>) -> String {
    let site = shared.brand.site_url;
    let host = site.split_once("://").map_or(site, |(_, host)| host);

    format!(
        "{} • {} · {}",
        shared.app.name,
        shared.app.version,
        host.trim_end_matches('/')
    )
}

pub(crate) fn channel_name(context: &Context) -> Option<&str> {
    context
        .channel_name
        .as_deref()
        .or(context.channel.as_deref())
        .filter(|name| !name.is_empty())
}
