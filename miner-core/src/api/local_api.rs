// ! Request/response shapes for the local API's own management resources:
// tokens, webhooks and the webhook delivery log. The
// resources the UI already shows (accounts, Drops, points, settings, logs,
// stats) keep their existing shapes elsewhere in this module; only their
// permission is new (see `miner-server`'s `local_api` module).
//
// `miner-kit` stays free of `ts-rs` (it has no UI of its own): `Permission`,
// `Preset` and `TokenExpiry` each get a small mirror enum here, the only
// place the boundary needs the bindings.

use jiff::Timestamp;
use miner_kit::local_api::dispatcher::WebhookDelivery;
use miner_kit::local_api::{Permission, Preset, TokenExpiry};
use miner_kit::remote_access::RemoteAccessMethod;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum LocalApiPermission {
    AccountsRead,
    AccountsWrite,
    AccountsDelete,
    DropsRead,
    DropsWrite,
    PointsRead,
    PointsWrite,
    PointsRedeem,
    PointsDelete,
    SettingsRead,
    SettingsWrite,
    LogsRead,
    Admin,
}

impl LocalApiPermission {
    pub fn to_permission(self) -> Permission {
        match self {
            Self::AccountsRead => Permission::AccountsRead,
            Self::AccountsWrite => Permission::AccountsWrite,
            Self::AccountsDelete => Permission::AccountsDelete,
            Self::DropsRead => Permission::DropsRead,
            Self::DropsWrite => Permission::DropsWrite,
            Self::PointsRead => Permission::PointsRead,
            Self::PointsWrite => Permission::PointsWrite,
            Self::PointsRedeem => Permission::PointsRedeem,
            Self::PointsDelete => Permission::PointsDelete,
            Self::SettingsRead => Permission::SettingsRead,
            Self::SettingsWrite => Permission::SettingsWrite,
            Self::LogsRead => Permission::LogsRead,
            Self::Admin => Permission::Admin,
        }
    }

    pub fn from_permission(permission: Permission) -> Self {
        match permission {
            Permission::AccountsRead => Self::AccountsRead,
            Permission::AccountsWrite => Self::AccountsWrite,
            Permission::AccountsDelete => Self::AccountsDelete,
            Permission::DropsRead => Self::DropsRead,
            Permission::DropsWrite => Self::DropsWrite,
            Permission::PointsRead => Self::PointsRead,
            Permission::PointsWrite => Self::PointsWrite,
            Permission::PointsRedeem => Self::PointsRedeem,
            Permission::PointsDelete => Self::PointsDelete,
            Permission::SettingsRead => Self::SettingsRead,
            Permission::SettingsWrite => Self::SettingsWrite,
            Permission::LogsRead => Self::LogsRead,
            Permission::Admin => Self::Admin,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum LocalApiPreset {
    ReadOnly,
    Control,
    Admin,
}

impl LocalApiPreset {
    pub fn to_preset(self) -> Preset {
        match self {
            Self::ReadOnly => Preset::ReadOnly,
            Self::Control => Preset::Control,
            Self::Admin => Preset::Admin,
        }
    }

    pub fn from_preset(preset: Preset) -> Self {
        match preset {
            Preset::ReadOnly => Self::ReadOnly,
            Preset::Control => Self::Control,
            Preset::Admin => Self::Admin,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum LocalApiTokenExpiry {
    Never,
    ThirtyDays,
    NinetyDays,
    OneYear,
}

impl LocalApiTokenExpiry {
    pub fn to_expiry(self) -> TokenExpiry {
        match self {
            Self::Never => TokenExpiry::Never,
            Self::ThirtyDays => TokenExpiry::ThirtyDays,
            Self::NinetyDays => TokenExpiry::NinetyDays,
            Self::OneYear => TokenExpiry::OneYear,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "CreateLocalApiTokenRequestType")]
pub struct CreateLocalApiTokenRequest {
    pub name: String,
    #[serde(default)]
    #[ts(optional)]
    pub preset: Option<LocalApiPreset>,
    #[serde(default)]
    pub permissions: Vec<LocalApiPermission>,
    #[serde(default)]
    pub allowlist: Vec<String>,
    pub expiry: LocalApiTokenExpiry,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "LocalApiTokenViewType")]
pub struct LocalApiTokenView {
    pub id: String,
    pub name: String,
    pub permissions: Vec<LocalApiPermission>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub preset: Option<LocalApiPreset>,
    pub allowlist: Vec<String>,
    pub created_at: Timestamp,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub expires_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub last_used_at: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "CreateLocalApiTokenResponseType")]
pub struct CreateLocalApiTokenResponse {
    pub secret: String,
    pub token: LocalApiTokenView,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "LocalApiTokensResponseType")]
pub struct LocalApiTokensResponse {
    pub tokens: Vec<LocalApiTokenView>,
}

// ! The local API's own switch, from the dashboard of a server (`POST /api/local-api/switch`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "LocalApiSwitchRequestType")]
pub struct LocalApiSwitchRequest {
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "LocalApiTokenIdRequestType")]
pub struct LocalApiTokenIdRequest {
    pub id: String,
}

// ! What a token's own self-revoke answers: the token it just revoked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "RevokedLocalApiTokenResponseType")]
pub struct RevokedLocalApiTokenResponse {
    pub revoked: LocalApiTokenView,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "CreateWebhookRequestType")]
pub struct CreateWebhookRequest {
    pub url: String,
    // ! `EventKind::as_str()` values; empty subscribes to every event.
    #[serde(default)]
    pub events: Vec<String>,
    #[serde(default)]
    pub allow_private: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "WebhookViewType")]
pub struct WebhookView {
    pub id: String,
    pub url: String,
    pub events: Vec<String>,
    pub enabled: bool,
    pub allow_private: bool,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "CreateWebhookResponseType")]
pub struct CreateWebhookResponse {
    pub secret: String,
    pub webhook: WebhookView,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "WebhooksResponseType")]
pub struct WebhooksResponse {
    pub webhooks: Vec<WebhookView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "UpdateWebhookRequestType")]
pub struct UpdateWebhookRequest {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub events: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub enabled: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "WebhookIdRequestType")]
pub struct WebhookIdRequest {
    pub id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "RegenerateWebhookSecretResponseType")]
pub struct RegenerateWebhookSecretResponse {
    pub secret: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(rename = "WebhookDeliveriesResponseType")]
pub struct WebhookDeliveriesResponse {
    pub deliveries: Vec<WebhookDelivery>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(rename = "StartRemoteAccessRequestType")]
pub struct StartRemoteAccessRequest {
    pub method: RemoteAccessMethod,
}
