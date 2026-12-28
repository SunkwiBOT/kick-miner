use std::fmt;

use miner_kit::feed::FeedError;
use miner_kit::http::ReadError;
use miner_kit::notifications;
use miner_kit::requests::{Failure, RequestFailure};
use miner_kit::server::access::Refusal;
use miner_kit::sql::DatabaseError;
use miner_kit::updates::Unreachable;
use miner_kit::vault::VaultError;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkErrorKind {
    Connect,
    Timeout,
    Other,
}

impl NetworkErrorKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Connect => "connection failed",
            Self::Timeout => "timed out",
            Self::Other => "request failed",
        }
    }
}

impl fmt::Display for NetworkErrorKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum Error {
    #[error("network error: {0}")]
    Network(String),
    #[error("network error: {0}")]
    Transport(NetworkErrorKind),
    #[error("the server answered with status {0}")]
    Status(reqwest::StatusCode),
    // ! A 400 whose JSON body names Kick's own refusal (`data.type`), kept for
    // the callers that act on it (a drop claim's `connect_url`); everywhere
    // else it behaves like `Status`.
    #[error("the server answered with status {0}")]
    Rejected(reqwest::StatusCode, String),
    #[error("the session was rejected")]
    Unauthorized,
    #[error("the server answered with an unexpected payload: {0}")]
    InvalidResponse(String),
    #[error("Kick refused the claim ({0})")]
    ClaimRefused(String),
    #[error("link the publisher account first: {0}")]
    GameAccountNotLinked(String),
    #[error("storage error: {0}")]
    Storage(String),
    #[error(
        "the data folder was written by version {0} of the app, newer than this one: install version {0} or a newer one from {page}",
        page = crate::updates::RELEASES_PAGE
    )]
    NewerData(String),
    #[error("the vault is locked")]
    VaultLocked,
    #[error("wrong passphrase")]
    WrongPassphrase,
    #[error("vault data is corrupted")]
    InvalidVault,
    #[error("unknown account {0}")]
    UnknownAccount(String),
    #[error("no Kick channel named {0}")]
    UnknownChannel(String),
    #[error("invalid proxy: {0}")]
    InvalidProxy(String),
    #[error("a proxy is saved but the settings key cannot open it")]
    ProxyUnreadable,
    #[error("invalid streamer login: {0}")]
    InvalidStreamerLogin(String),
    #[error(
        "{0} is the account's own channel: Kick credits neither channel points nor Drops there"
    )]
    OwnChannel(String),
    #[error("no other live channel can take over")]
    NoOtherChannel,
    #[error("set a password before locking the app")]
    PassphraseRequired,
    #[error("the catalogue asked to wait before the next refresh")]
    CatalogRateLimited,
    #[error("too many wrong passphrases in a row")]
    TooManyAttempts,
    #[error("not available in this version of the app")]
    NotSupported,
    #[error("invalid request: {0}")]
    InvalidRequest(String),
    #[error("invalid notification template: {0}")]
    InvalidTemplate(String),
    #[error("notification error: {0}")]
    Notification(String),
    #[error("the address points to the local network, refused on a public dashboard")]
    WebhookLocalAddress,
    #[error("too many tries in a row: wait a moment")]
    ActionRateLimited,
    #[error("the pasted session is invalid or expired")]
    InvalidToken,
    #[error("the request was blocked by a security check: {0}")]
    Blocked(String),
    #[error("kick-alerts.com could not be reached")]
    AccountUnreachable,
    #[error("not signed in to kick-alerts.com")]
    AccountSignedOut,
    #[error("kick-alerts.com refused the request: {0}")]
    AccountRefused(String),
    #[error("the token lacks the {0} permission")]
    MissingPermission(String),
    #[error("unknown, expired or not-allowed-from-here local API token")]
    TokenRejected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(rename = "ErrorApiMessage", repr(enum = name))]
pub enum ErrorCode {
    NetworkError,
    // ! Its data address stays silent while another of its addresses answers (`Reach`).
    DataBlocked,
    KickUnavailable,
    SessionExpired,
    InvalidResponse,
    KickRejected,
    GameAccountNotLinked,
    StorageError,
    NewerData,
    VaultLocked,
    WrongPassphrase,
    InvalidVault,
    UnknownAccount,
    UnknownChannel,
    InvalidProxy,
    ProxyUnreadable,
    InvalidStreamerLogin,
    OwnChannel,
    NoOtherChannel,
    PassphraseRequired,
    NotificationFailed,
    WebhookLocalAddress,
    WatchSocketBlocked,
    WatchSocketUnreachable,
    CatalogRateLimited,
    NotSupported,
    Unauthorized,
    WrongPassword,
    PasswordNotChosen,
    PasswordAlreadyChosen,
    PasswordTooWeak,
    TooManyAttempts,
    HttpsRequired,
    ForwardedForRequired,
    ProxyNotLocal,
    HostNotAllowed,
    CrossSiteRequest,
    UpdateSignatureRefused,
    UpdateInstallFailed,
    InvalidRequest,
    InvalidTemplate,
    NotFound,
    ServerUnreachable,
    UnknownError,
    ActionRateLimited,
    InvalidToken,
    OpenUrlRefused,
    OpenUrlFailed,
    RequestBlocked,
    AccountUnreachable,
    AccountSignedOut,
    AccountRefused,
    MissingPermission,
    AppOnly,
}

impl ErrorCode {
    // ! Kick refused the session or blocked its requests, its viewer socket credits nothing, or
    // the account's proxy cannot be used: nothing progresses until the user acts. Any other
    // problem leaves the account farming, or is retried on the next pass.
    pub fn stops_account(self) -> bool {
        matches!(
            self,
            Self::SessionExpired
                | Self::RequestBlocked
                | Self::WatchSocketBlocked
                | Self::WatchSocketUnreachable
                | Self::InvalidProxy
                | Self::ProxyUnreadable
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "ApiErrorType")]
pub struct ApiError {
    pub code: ErrorCode,
}

impl ApiError {
    pub fn new(code: ErrorCode) -> Self {
        Self { code }
    }
}

impl Error {
    // ! Kick has nothing at that address: no answer to ask for again, unlike any other failure.
    pub fn not_found(&self) -> bool {
        matches!(self, Error::Status(status) if *status == reqwest::StatusCode::NOT_FOUND)
    }

    pub fn code(&self) -> ErrorCode {
        match self {
            Error::Network(_) | Error::Transport(_) => ErrorCode::NetworkError,
            Error::Status(status) if status.is_server_error() => ErrorCode::KickUnavailable,
            Error::Status(_) | Error::Rejected(..) => ErrorCode::KickRejected,
            Error::Unauthorized => ErrorCode::SessionExpired,
            Error::InvalidResponse(_) => ErrorCode::InvalidResponse,
            Error::ClaimRefused(_) => ErrorCode::KickRejected,
            Error::GameAccountNotLinked(_) => ErrorCode::GameAccountNotLinked,
            Error::Storage(_) => ErrorCode::StorageError,
            Error::NewerData(_) => ErrorCode::NewerData,
            Error::VaultLocked => ErrorCode::VaultLocked,
            Error::WrongPassphrase => ErrorCode::WrongPassphrase,
            Error::InvalidVault => ErrorCode::InvalidVault,
            Error::UnknownAccount(_) => ErrorCode::UnknownAccount,
            Error::UnknownChannel(_) => ErrorCode::UnknownChannel,
            Error::InvalidRequest(_) => ErrorCode::InvalidRequest,
            Error::InvalidTemplate(_) => ErrorCode::InvalidTemplate,
            Error::InvalidProxy(_) => ErrorCode::InvalidProxy,
            Error::ProxyUnreadable => ErrorCode::ProxyUnreadable,
            Error::InvalidStreamerLogin(_) => ErrorCode::InvalidStreamerLogin,
            Error::OwnChannel(_) => ErrorCode::OwnChannel,
            Error::NoOtherChannel => ErrorCode::NoOtherChannel,
            Error::PassphraseRequired => ErrorCode::PassphraseRequired,
            Error::CatalogRateLimited => ErrorCode::CatalogRateLimited,
            Error::TooManyAttempts => ErrorCode::TooManyAttempts,
            Error::NotSupported => ErrorCode::NotSupported,
            Error::Notification(_) => ErrorCode::NotificationFailed,
            Error::WebhookLocalAddress => ErrorCode::WebhookLocalAddress,
            Error::ActionRateLimited => ErrorCode::ActionRateLimited,
            Error::InvalidToken => ErrorCode::InvalidToken,
            Error::Blocked(_) => ErrorCode::RequestBlocked,
            Error::AccountUnreachable => ErrorCode::AccountUnreachable,
            Error::AccountSignedOut => ErrorCode::AccountSignedOut,
            Error::AccountRefused(_) => ErrorCode::AccountRefused,
            Error::MissingPermission(_) => ErrorCode::MissingPermission,
            Error::TokenRejected => ErrorCode::Unauthorized,
        }
    }

    pub fn refusal(&self) -> bool {
        matches!(
            self,
            Error::ClaimRefused(_)
                | Error::GameAccountNotLinked(_)
                | Error::VaultLocked
                | Error::WrongPassphrase
                | Error::UnknownAccount(_)
                | Error::UnknownChannel(_)
                | Error::InvalidProxy(_)
                | Error::ProxyUnreadable
                | Error::InvalidStreamerLogin(_)
                | Error::OwnChannel(_)
                | Error::NoOtherChannel
                | Error::PassphraseRequired
                | Error::CatalogRateLimited
                | Error::TooManyAttempts
                | Error::NotSupported
                | Error::InvalidRequest(_)
                | Error::InvalidTemplate(_)
                | Error::ActionRateLimited
                | Error::InvalidToken
                | Error::Blocked(_)
                | Error::AccountSignedOut
                | Error::MissingPermission(_)
                | Error::WebhookLocalAddress
                | Error::TokenRejected
        )
    }
}

impl From<VaultError> for Error {
    fn from(error: VaultError) -> Self {
        match error {
            VaultError::Invalid => Self::InvalidVault,
            VaultError::WrongPassphrase => Self::WrongPassphrase,
            VaultError::Storage(detail) => Self::Storage(detail),
        }
    }
}

impl From<Refusal> for ErrorCode {
    fn from(refusal: Refusal) -> Self {
        match refusal {
            Refusal::HostNotAllowed => Self::HostNotAllowed,
            Refusal::ProxyNotLocal | Refusal::PeerNotLocal => Self::ProxyNotLocal,
            Refusal::HttpsRequired => Self::HttpsRequired,
            Refusal::ForwardedForRequired => Self::ForwardedForRequired,
        }
    }
}

impl From<Error> for ApiError {
    fn from(error: Error) -> Self {
        let code = error.code();

        if error.refusal() {
            tracing::info!(code = ?code, "{error}");
        } else {
            tracing::warn!(code = ?code, "{error}");
        }

        Self { code }
    }
}

impl RequestFailure for Error {
    fn failure(&self) -> Failure {
        match self {
            Error::Status(status) | Error::Rejected(status, _) => Failure::Answered(*status),
            Error::Unauthorized => Failure::Answered(reqwest::StatusCode::UNAUTHORIZED),
            Error::Transport(NetworkErrorKind::Timeout) => Failure::Timeout,
            Error::Transport(NetworkErrorKind::Connect) => Failure::Connect,
            Error::Transport(NetworkErrorKind::Other) => Failure::Network(None),
            other => Failure::Network(Some(other.to_string())),
        }
    }
}

impl From<Unreachable> for ErrorCode {
    fn from(_: Unreachable) -> Self {
        Self::NetworkError
    }
}

impl From<DatabaseError> for Error {
    fn from(error: DatabaseError) -> Self {
        match error {
            DatabaseError::Sql(error) => error.into(),
            DatabaseError::Unreadable { .. } => crate::store::foreign_data_error(&error),
            DatabaseError::Vault(error) => error.into(),
        }
    }
}

impl From<notifications::Error> for Error {
    fn from(error: notifications::Error) -> Self {
        match error {
            notifications::Error::Failed(message) => Self::Notification(message),
            notifications::Error::Network(kind) => Self::Network(kind.to_owned()),
            notifications::Error::Unreachable => Self::Network("connection failed".to_owned()),
            notifications::Error::LocalAddress => Self::WebhookLocalAddress,
        }
    }
}

impl From<FeedError> for Error {
    fn from(error: FeedError) -> Self {
        match error {
            FeedError::RateLimited => Self::CatalogRateLimited,
            FeedError::Status(status) if status.is_server_error() => Self::AccountUnreachable,
            FeedError::Status(status) => Self::AccountRefused(status.to_string()),
            FeedError::Network(_) => Self::AccountUnreachable,
            FeedError::Invalid(message) => Self::InvalidResponse(message),
            FeedError::ProxyUnusable => Self::ProxyUnreadable,
        }
    }
}

impl From<ReadError> for Error {
    fn from(error: ReadError) -> Self {
        match error {
            ReadError::TooLarge => Self::InvalidResponse(error.to_string()),
            ReadError::Transport(error) => error.into(),
        }
    }
}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        if let Some(status) = error.status() {
            return Error::Status(status);
        }

        // ! Never keep the URL: signed playback URLs and tokens can appear in it.
        let kind = if error.is_timeout() {
            NetworkErrorKind::Timeout
        } else if error.is_connect() {
            NetworkErrorKind::Connect
        } else {
            NetworkErrorKind::Other
        };

        Error::Transport(kind)
    }
}

impl From<rusqlite::Error> for Error {
    fn from(error: rusqlite::Error) -> Self {
        Error::Storage(error.to_string())
    }
}

impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        Error::InvalidResponse(error.to_string())
    }
}
