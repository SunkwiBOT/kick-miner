mod command;
mod local_api;
mod push;
mod queries;
mod responses;
mod views;

pub use command::{Command, CommandName, SettingsCaller};
pub use local_api::{
    CreateLocalApiTokenRequest, CreateLocalApiTokenResponse, CreateWebhookRequest,
    CreateWebhookResponse, LocalApiPermission, LocalApiPreset, LocalApiSwitchRequest,
    LocalApiTokenExpiry, LocalApiTokenIdRequest, LocalApiTokenView, LocalApiTokensResponse,
    RegenerateWebhookSecretResponse, RevokedLocalApiTokenResponse, StartRemoteAccessRequest,
    UpdateWebhookRequest, WebhookDeliveriesResponse, WebhookIdRequest, WebhookView,
    WebhooksResponse,
};
pub use miner_kit::local_api::dispatcher::{WebhookDelivery, WebhookDeliveryOutcome};
pub use miner_kit::local_api::listen::{
    LocalApiReach, LocalApiServerProblem, LocalApiServerStatus,
};
pub use miner_kit::notifications::{
    NotificationPreview, NotificationPreviewEntry, NotificationPreviewRequest, NotificationTarget,
    NotificationTestRequest,
};
pub use miner_kit::predictions::bets::{
    BetsExport, BetsExportQuery, StrategyHistory, StrategyHistoryQuery,
};
pub use miner_kit::predictions::journal::JournalPredictionsPage;
pub use miner_kit::remote_access::{RemoteAccessMethod, RemoteAccessProblem, RemoteAccessStatus};
pub use miner_kit::server::access::ForwardedHeader;
pub use miner_kit::server::password::{PasswordOrigin, PasswordStatus};
pub use miner_kit::server::sessions::SocketClose;
pub use miner_kit::summary::{SummaryPreviewRequest, SummaryTestRequest};
pub use push::{DesktopEvent, ServerMessage, ServerMessageKind};
pub use queries::{
    ChangePasswordRequest, ChannelQuery, ChannelsLookupRequest, CheckPastedTokenRequest,
    DashboardLoginRequest, FollowsQuery, HistoryCurveQuery, HistoryExportQuery,
    HistoryPredictionsQuery, HistoryQuery, HistoryStatsQuery, ImportTokensRequest, LogFileQuery,
    LogsQuery, PredictionExportQuery, ProxyTestRequest, ProxyTestTarget, RequestsQuery,
    SearchQuery,
};
pub use responses::{
    AccountSignInResponse, AppInfo, AppInfoResponse, AuthResponse, AuthStatus, AutostartResponse,
    CatalogResponse, CategoryCount, ChannelResponse, ChannelsLookupResponse,
    CheckPastedTokenResponse, DropsByCategory, FollowsResponse, HistoryCurveResponse,
    HistoryExportResponse, HistoryResponse, HistoryStatsResponse, ImportTokensResponse,
    LogFilesResponse, LogsResponse, NotificationPreviewResponse, NotificationTest, PointsByDay,
    PredictionExportResponse, ProxyTestResponse, RequestsResponse, SearchResponse,
    SnapshotResponse, StartupProblem, StartupProblemResponse, StreamerMinutes, StreamerPoints,
    StreamerPredictions, UpdateCheck, UpdateCheckResponse,
};
pub use views::{
    AccountConnection, AccountProfile, AccountSignIn, AccountSignInStatus, AccountSnapshot,
    AccountStats, AccountStatus, AccountView, BinaryAsset, CampaignProgress, CatalogView,
    ChallengeView, CoreLimits, DropProgressView, DropState, GamificationView, ImportTokenOutcome,
    ImportTokenOutcomeKind, ImportTokensFlowStatus, ImportTokensFlowView, KickMarker,
    PinnedRulesView, ReachedMilestone, SlotView, Snapshot, StreakView, StreamerView, TokenCheck,
};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub use miner_kit::accounts_file::{
    ExportRequest as ExportAccountsRequest, ExportResponse as ExportAccountsResponse,
    OpenRequest as OpenAccountsFileRequest,
};
pub use miner_kit::install::InstallKind;
pub use miner_kit::updates::{AvailableUpdate, VersionNotes};

pub type AccountsFileOpening = miner_kit::accounts_file::Opening<crate::config::AccountSettings>;
pub type ImportAccountsRequest = miner_kit::accounts_file::ImportRequest<NewAccountSettings>;

// ! As every save of the settings: a missing or misspelt key is refused, never taken as its default.
#[derive(Clone, Deserialize)]
#[serde(transparent)]
pub struct NewAccountSettings(
    #[serde(deserialize_with = "crate::config::strict_account_settings")]
    pub  crate::config::AccountSettings,
);

// ! The app's slug names its pages in Home Assistant (`/config/app/<slug>/…`); it is
// only known, and only set, for `InstallKind::HomeAssistant`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installation {
    pub kind: InstallKind,
    pub home_assistant_slug: Option<String>,
}

impl Installation {
    pub fn new(kind: InstallKind) -> Self {
        Self {
            kind,
            home_assistant_slug: None,
        }
    }
}

// ! Matches the release workflow's Linux server asset names
// (`kick-miner-server_linux_x64`/`_linux_arm64`, `.github/workflows/release.yml`):
// the only other place this name is built.
pub const BINARY_ASSET_PREFIX: &str = "kick-miner-server_";

// ! `std::env::consts` names the processor the way Rust does (`x86_64`/`aarch64`); the
// release asset names it the way the Docker build's platform folders do instead. Only
// Linux has a release asset: a server built elsewhere gets no update steps.
pub fn binary_asset_arch() -> Option<&'static str> {
    asset_arch(std::env::consts::OS, std::env::consts::ARCH)
}

fn asset_arch(os: &str, arch: &str) -> Option<&'static str> {
    match (os, arch) {
        ("linux", "x86_64") => Some("linux_x64"),
        ("linux", "aarch64") => Some("linux_arm64"),
        _ => None,
    }
}

// ! The host an account's Drops and level, the live channels and each live to watch are read on: a
// network that blocks it alone leaves the account signed in, its channels read and nothing farmed
// (`ErrorCode::DataBlocked`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(repr(enum = name))]
pub enum DataHost {
    #[serde(rename = "web.kick.com")]
    Web,
}

// ! The host the viewer socket, the only thing crediting watch time, needs reachable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(repr(enum = name))]
pub enum WatchSocketHost {
    #[serde(rename = "websockets.kick.com")]
    Websockets,
}

impl WatchSocketHost {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Websockets => "websockets.kick.com",
        }
    }
}

// ! Kick's own pages share a channel address's shape (`kick.com/<page>`): a
// login is never one of these.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(repr(enum = name))]
pub enum KickPage {
    #[serde(rename = "videos")]
    Videos,
    #[serde(rename = "categories")]
    Categories,
    #[serde(rename = "category")]
    Category,
    #[serde(rename = "browse")]
    Browse,
    #[serde(rename = "settings")]
    Settings,
    #[serde(rename = "search")]
    Search,
    #[serde(rename = "dashboard")]
    Dashboard,
    #[serde(rename = "clips")]
    Clips,
    #[serde(rename = "wallet")]
    Wallet,
    #[serde(rename = "subscriptions")]
    Subscriptions,
    #[serde(rename = "following")]
    Following,
    #[serde(rename = "messages")]
    Messages,
    #[serde(rename = "leaderboards")]
    Leaderboards,
    #[serde(rename = "tv")]
    Tv,
}

impl KickPage {
    pub const ALL: [Self; 14] = [
        Self::Videos,
        Self::Categories,
        Self::Category,
        Self::Browse,
        Self::Settings,
        Self::Search,
        Self::Dashboard,
        Self::Clips,
        Self::Wallet,
        Self::Subscriptions,
        Self::Following,
        Self::Messages,
        Self::Leaderboards,
        Self::Tv,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Videos => "videos",
            Self::Categories => "categories",
            Self::Category => "category",
            Self::Browse => "browse",
            Self::Settings => "settings",
            Self::Search => "search",
            Self::Dashboard => "dashboard",
            Self::Clips => "clips",
            Self::Wallet => "wallet",
            Self::Subscriptions => "subscriptions",
            Self::Following => "following",
            Self::Messages => "messages",
            Self::Leaderboards => "leaderboards",
            Self::Tv => "tv",
        }
    }
}

pub const SNAPSHOT_PUSH_DEBOUNCE_MS: u64 = 700;

pub const CHANNELS_LOOKUP_MAX: usize = 500;

pub const FOLLOWS_MAX: usize = 1_000;

// ! Each line is checked one at a time against Kick's own rate limit: a
// short list stays quick, a long one would make the sequential check feel stuck.
pub const TOKENS_IMPORT_MAX: usize = 50;

// ! Comfortably past any real session token: a longer line is pasted
// garbage, refused before it ever reaches Kick.
pub const TOKEN_LINE_MAX_CHARS: usize = 256;

pub const HISTORY_LIMIT_MAX: u32 = 500;
pub const HISTORY_LIMIT_DEFAULT: u32 = 100;
pub const HISTORY_EXPORT_MAX: usize = 10_000;
// ! How many rows the stats page's "top streamers" lists keep, past the one
// shown in a tile's empty space.
pub const HISTORY_STATS_TOP_MAX: usize = 10;
// ! How many channels a day's reason names on the stats page's chart, past
// which it only counts them.
pub const HISTORY_STATS_DAY_CHANNELS_MAX: usize = 5;
// ! The stats page and the per-streamer curve are asked for one bounded span
// at a time, never the whole retention window; this caps it regardless of
// `history_retention`, well above any period the UI offers.
pub const HISTORY_STATS_MAX_SPAN_DAYS: i64 = 400;

pub const LOGS_LIMIT_DEFAULT: u32 = 100;
pub const LOGS_LIMIT_MAX: u32 = 100;

pub const REQUESTS_LIMIT_DEFAULT: u32 = 100;
pub const REQUESTS_LIMIT_MAX: u32 = 500;

// ! An HTTP method a route answers; every other one answers `404 NOT_FOUND`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpMethod {
    Get,
    Post,
    Delete,
}

impl HttpMethod {
    pub const ALL: [Self; 3] = [Self::Get, Self::Post, Self::Delete];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Delete => "DELETE",
        }
    }
}

// ! One table for each route's name, path and methods: the enum, `path()`,
// `methods()` and `from_path()` (a route's required local API permission,
// looked up from a raw request path) never drift apart, and the router, the
// UI and `docs/LOCAL-API.md` are each checked against it.
macro_rules! api_routes {
    ($name:ident as $ts_name:tt { $($route:ident => $path:tt [$($method:ident)+],)* }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
        #[ts(rename = $ts_name, repr(enum = name))]
        pub enum $name {
            $(#[serde(rename = $path)] $route,)*
        }

        impl $name {
            pub const ALL: &[Self] = &[$(Self::$route,)*];

            pub const fn path(self) -> &'static str {
                match self {
                    $(Self::$route => $path,)*
                }
            }

            pub fn methods(self) -> &'static [HttpMethod] {
                match self {
                    $(Self::$route => &[$(HttpMethod::$method,)+],)*
                }
            }

            pub fn from_path(path: &str) -> Option<Self> {
                match path {
                    $($path => Some(Self::$route),)*
                    _ => None,
                }
            }
        }
    };
}

api_routes! { ApiRoute as "RoutesApi" {
    Health => "/api/health" [Get],
    Auth => "/api/auth" [Get Post Delete],
    ChoosePassword => "/api/auth/choose-password" [Post],
    ChangePassword => "/api/auth/change-password" [Post],
    Activity => "/api/activity" [Post],
    App => "/api/app" [Get],
    Snapshot => "/api/snapshot" [Get],
    Command => "/api/command" [Post],
    Catalog => "/api/catalog" [Get],
    UpdatesCheck => "/api/updates/check" [Post],
    CheckPastedToken => "/api/login-flow/check-token" [Post],
    ImportTokens => "/api/login-flow/import-tokens" [Post],
    AccountsFileExport => "/api/accounts-file/export" [Post],
    AccountsFileOpen => "/api/accounts-file/open" [Post],
    AccountsFileImport => "/api/accounts-file/import" [Post],
    AccountSignIn => "/api/site-account/sign-in" [Post],
    Channel => "/api/channel" [Get],
    ChannelsLookup => "/api/channels/lookup" [Post],
    Search => "/api/search" [Get],
    Follows => "/api/follows" [Get],
    NotificationsTest => "/api/notifications/test" [Post],
    NotificationsPreview => "/api/notifications/preview" [Post],
    NotificationsSummaryPreview => "/api/notifications/summary/preview" [Post],
    NotificationsSummaryTest => "/api/notifications/summary/test" [Post],
    ProxyTest => "/api/proxy/test" [Post],
    History => "/api/history" [Get],
    HistoryExport => "/api/history/export" [Get],
    HistoryPredictions => "/api/history/predictions" [Get],
    PredictionsExport => "/api/predictions/export" [Get],
    Bets => "/api/bets" [Get],
    BetsExport => "/api/bets/export" [Get],
    HistoryStats => "/api/history/stats" [Get],
    HistoryCurve => "/api/history/curve" [Get],
    ViewState => "/api/view-state" [Get],
    ViewStateUpdate => "/api/view-state/update" [Post],
    Logs => "/api/logs" [Get],
    LogFiles => "/api/logs/files" [Get],
    LogFile => "/api/logs/file" [Get],
    Requests => "/api/requests" [Get],
    Events => "/api/events" [Get],
    LocalApiSwitch => "/api/local-api/switch" [Post],
    LocalApiTokens => "/api/local-api/tokens" [Get Post],
    LocalApiTokenRevoke => "/api/local-api/tokens/revoke" [Post],
    LocalApiTokenRevokeSelf => "/api/local-api/tokens/revoke-self" [Post],
    LocalApiWebhooks => "/api/local-api/webhooks" [Get Post],
    LocalApiWebhookUpdate => "/api/local-api/webhooks/update" [Post],
    LocalApiWebhookDelete => "/api/local-api/webhooks/delete" [Post],
    LocalApiWebhookRegenerateSecret => "/api/local-api/webhooks/regenerate-secret" [Post],
    LocalApiWebhookTest => "/api/local-api/webhooks/test" [Post],
    LocalApiWebhookDeliveries => "/api/local-api/webhooks/deliveries" [Get],
    LocalApiEvents => "/api/local-api/events" [Get],
} }
