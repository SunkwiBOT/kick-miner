// ! What the desktop app's remote access panel shows: the method running, its
// address, or why the last start failed.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
pub enum RemoteAccessMethod {
    CloudflareQuickTunnel,
    Tailscale,
}

// ! Why remote access is not running, told in the user's language by the
// UI: the tools' own output stays in the logs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
pub enum RemoteAccessProblem {
    PasswordTooShort,
    CloudflaredFailed,
    TailscaleUnavailable,
    TailscaleNoAddress,
    ServerFailed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "RemoteAccessStatusType")
)]
pub struct RemoteAccessStatus {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub method: Option<RemoteAccessMethod>,
    // ! The reachable address; set whenever `method` is.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub url: Option<String>,
    // ! The last start that failed, or why the running session ended on its
    // own; cleared by the next start or stop.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub problem: Option<RemoteAccessProblem>,
    pub cloudflared_available: bool,
    pub tailscale_available: bool,
    pub password_min_chars: u32,
}
