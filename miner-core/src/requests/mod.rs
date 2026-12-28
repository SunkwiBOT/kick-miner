use std::sync::Arc;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::store::Store;

pub use miner_kit::requests::{
    address_target, bucket_end, bucket_of, url_target, RequestCursor, RequestGroup, RequestOutcome,
    RequestSource, SocketEvent, BUCKET_MINUTES, LIVE_CAPACITY, REPORT_MAX,
};

pub type RequestLog = miner_kit::requests::RequestLog<RequestKind>;
pub type Pending = miner_kit::requests::Pending<RequestKind>;
pub type RequestEntry = miner_kit::requests::RequestEntry<RequestKind>;
pub type RequestFilter<'a> = miner_kit::requests::RequestFilter<'a, RequestKind>;
pub type RequestPage = miner_kit::requests::RequestPage<RequestKind>;

// ! The app's journal: kept in `store` across restarts (memory only without
// one), its targets and details redacted with the app's own rules.
pub fn log(store: Option<Store>) -> RequestLog {
    RequestLog::new(
        store.map(|store| Arc::new(store) as Arc<dyn miner_kit::sql::Database>),
        crate::logs::redactor(),
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum RequestKind {
    Auth,
    Api,
    ViewerSocket,
    Catalog,
    Discord,
    Telegram,
    Ntfy,
    Webhook,
    Picture,
    UpdateCheck,
    UpdateDownload,
    ProxyTest,
}

impl miner_kit::requests::RequestKind for RequestKind {
    const ALL: &'static [Self] = &[
        Self::Auth,
        Self::Api,
        Self::ViewerSocket,
        Self::Catalog,
        Self::Discord,
        Self::Telegram,
        Self::Ntfy,
        Self::Webhook,
        Self::Picture,
        Self::UpdateCheck,
        Self::UpdateDownload,
        Self::ProxyTest,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::Auth => "AUTH",
            Self::Api => "API",
            Self::ViewerSocket => "VIEWER_SOCKET",
            Self::Catalog => "CATALOG",
            Self::Discord => "DISCORD",
            Self::Telegram => "TELEGRAM",
            Self::Ntfy => "NTFY",
            Self::Webhook => "WEBHOOK",
            Self::Picture => "PICTURE",
            Self::UpdateCheck => "UPDATE_CHECK",
            Self::UpdateDownload => "UPDATE_DOWNLOAD",
            Self::ProxyTest => "PROXY_TEST",
        }
    }
}
