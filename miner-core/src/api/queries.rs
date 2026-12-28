use jiff::Timestamp;
use std::fmt;
use std::marker::PhantomData;

use serde::de::{self, IntoDeserializer, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use ts_rs::TS;

use crate::config::AccountSettingsPatch;
use crate::events::{EventCategory, EventKind};
use crate::requests::RequestKind;
use miner_kit::logs::LogLevel;
use miner_kit::predictions::ExportFormat;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "ChannelsLookupRequestType")]
pub struct ChannelsLookupRequest {
    pub logins: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "FollowsQueryType")]
pub struct FollowsQuery {
    pub account_id: String,
}

fn listed<'de, D, T>(deserializer: D) -> Result<Option<Vec<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    struct Listed<T>(PhantomData<T>);

    impl<'de, T: Deserialize<'de>> Visitor<'de> for Listed<T> {
        type Value = Option<Vec<T>>;

        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            formatter.write_str("a list, or its items joined by commas")
        }

        fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
            value
                .split(',')
                .filter(|item| !item.is_empty())
                .map(|item| T::deserialize(IntoDeserializer::<E>::into_deserializer(item)))
                .collect::<Result<_, _>>()
                .map(Some)
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<Self::Value, A::Error> {
            let mut list = Vec::new();

            while let Some(item) = items.next_element()? {
                list.push(item);
            }

            Ok(Some(list))
        }

        fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }

        fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }
    }

    deserializer.deserialize_any(Listed(PhantomData))
}

fn listed_required<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    struct ListedRequired<T>(PhantomData<T>);

    impl<'de, T: Deserialize<'de>> Visitor<'de> for ListedRequired<T> {
        type Value = Vec<T>;

        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            formatter.write_str("a list, or its items joined by commas")
        }

        fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
            value
                .split(',')
                .filter(|item| !item.is_empty())
                .map(|item| T::deserialize(IntoDeserializer::<E>::into_deserializer(item)))
                .collect()
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<Self::Value, A::Error> {
            let mut list = Vec::new();

            while let Some(item) = items.next_element()? {
                list.push(item);
            }

            Ok(list)
        }
    }

    deserializer.deserialize_any(ListedRequired(PhantomData))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "HistoryQueryType")]
pub struct HistoryQuery {
    #[serde(
        default,
        deserialize_with = "listed",
        skip_serializing_if = "Option::is_none"
    )]
    #[ts(optional)]
    pub account_ids: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub category: Option<EventCategory>,
    #[serde(
        default,
        deserialize_with = "listed",
        skip_serializing_if = "Option::is_none"
    )]
    #[ts(optional)]
    pub kinds: Option<Vec<EventKind>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub before_id: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub limit: Option<u32>,
}

// ! `before_at` and `before_row` come together, as the page before gave them (`next`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "HistoryPredictionsQueryType")]
pub struct HistoryPredictionsQuery {
    #[serde(
        default,
        deserialize_with = "listed",
        skip_serializing_if = "Option::is_none"
    )]
    #[ts(optional)]
    pub account_ids: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub before_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub before_row: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "HistoryStatsQueryType")]
pub struct HistoryStatsQuery {
    #[serde(
        default,
        deserialize_with = "listed",
        skip_serializing_if = "Option::is_none"
    )]
    #[ts(optional)]
    pub account_ids: Option<Vec<String>>,
    pub since: Timestamp,
    pub until: Timestamp,
    // ! Ascending local-midnight instants for the period, in the caller's
    // own zone; clamped server-side to `since`/`until`. Sent as a comma
    // list like the optional fields above, but never missing, hence
    // `listed_required` instead of `listed` and no `Option` wrapper.
    #[serde(deserialize_with = "listed_required")]
    pub day_boundaries: Vec<Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "HistoryCurveQueryType")]
pub struct HistoryCurveQuery {
    pub account_id: String,
    pub channel: String,
    pub since: Timestamp,
    pub until: Timestamp,
}

// ! One of the log files `LogFilesResponse` lists, by its name alone: never a path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "LogFileQueryType")]
pub struct LogFileQuery {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "LogsQueryType")]
pub struct LogsQuery {
    #[serde(
        default,
        deserialize_with = "listed",
        skip_serializing_if = "Option::is_none"
    )]
    #[ts(optional)]
    pub account_ids: Option<Vec<String>>,
    #[serde(
        default,
        deserialize_with = "listed",
        skip_serializing_if = "Option::is_none"
    )]
    #[ts(optional)]
    pub levels: Option<Vec<LogLevel>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub before_id: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub limit: Option<u32>,
}

// ! Live requests come first, then stored ones: a page carries on with the cursor of the part it ended in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "RequestsQueryType")]
pub struct RequestsQuery {
    #[serde(
        default,
        deserialize_with = "listed",
        skip_serializing_if = "Option::is_none"
    )]
    #[ts(optional)]
    pub account_ids: Option<Vec<String>>,
    #[serde(
        default,
        deserialize_with = "listed",
        skip_serializing_if = "Option::is_none"
    )]
    #[ts(optional)]
    pub kinds: Option<Vec<RequestKind>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub errors_only: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub before_live_id: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub before_stored_id: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "ChannelQueryType")]
pub struct ChannelQuery {
    pub login: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "SearchQueryType")]
pub struct SearchQuery {
    pub query: String,
}

// ! What a proxy test reaches: Kick for the accounts' proxies,
// kick-alerts.com for the catalogue's own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum ProxyTestTarget {
    #[default]
    Kick,
    Account,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "ProxyTestRequestType")]
pub struct ProxyTestRequest {
    pub url: String,
    #[serde(default)]
    pub target: ProxyTestTarget,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "DashboardLoginRequestType")]
pub struct DashboardLoginRequest {
    pub password: String,
}

impl std::fmt::Debug for DashboardLoginRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DashboardLoginRequest { .. }")
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "ChangePasswordRequestType")]
pub struct ChangePasswordRequest {
    pub current: String,
    pub next: String,
}

impl std::fmt::Debug for ChangePasswordRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ChangePasswordRequest { .. }")
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "CheckPastedTokenRequestType")]
pub struct CheckPastedTokenRequest {
    pub token: String,
}

impl std::fmt::Debug for CheckPastedTokenRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("CheckPastedTokenRequest { .. }")
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "ImportTokensRequestType")]
pub struct ImportTokensRequest {
    pub tokens: Vec<String>,
    pub settings: AccountSettingsPatch,
    pub apply_existing_settings: bool,
}

impl std::fmt::Debug for ImportTokensRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ImportTokensRequest")
            .field("tokens", &format_args!("[redacted; {}]", self.tokens.len()))
            .field("settings", &self.settings)
            .field("apply_existing_settings", &self.apply_existing_settings)
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "HistoryExportQueryType")]
pub struct HistoryExportQuery {
    #[serde(
        default,
        deserialize_with = "listed",
        skip_serializing_if = "Option::is_none"
    )]
    #[ts(optional)]
    pub account_ids: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "PredictionExportQueryType")]
pub struct PredictionExportQuery {
    #[serde(
        default,
        deserialize_with = "listed",
        skip_serializing_if = "Option::is_none"
    )]
    #[ts(optional)]
    pub account_ids: Option<Vec<String>>,
    #[serde(
        default,
        deserialize_with = "listed",
        skip_serializing_if = "Option::is_none"
    )]
    #[ts(optional)]
    pub channels: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub since: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub until: Option<Timestamp>,
    pub format: ExportFormat,
}
