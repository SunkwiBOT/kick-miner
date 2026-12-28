use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::config::{AccountSettings, GlobalSettings, NoticeKey};

// ! One list of commands: `CommandName` and `name()` follow it.
macro_rules! commands {
    ($(#[$meta:meta])* pub enum Command { $($(#[$variant_meta:meta])* $variant:ident { $($body:tt)* },)* }) => {
        $(#[$meta])*
        pub enum Command {
            $($(#[$variant_meta])* $variant { $($body)* },)*
        }

        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
        #[serde(rename_all = "SCREAMING_SNAKE_CASE")]
        #[ts(repr(enum = name))]
        pub enum CommandName {
            $($variant,)*
        }

        impl Command {
            pub fn name(&self) -> CommandName {
                match self {
                    $(Self::$variant { .. } => CommandName::$variant,)*
                }
            }
        }
    };
}

// ! Variants without fields are `{}`: serde ignores unknown keys on unit variants of a tagged enum.
commands! {
    #[derive(Clone, PartialEq, Serialize, Deserialize, TS)]
    #[serde(
        tag = "command",
        rename_all = "SCREAMING_SNAKE_CASE",
        deny_unknown_fields
    )]
    #[ts(rename = "CommandType")]
    pub enum Command {
        CancelImportTokens {},
        DismissImportTokens {},
        RemoveAccount {
            account_id: String,
        },
        SetAccountSettings {
            account_id: String,
            #[serde(deserialize_with = "crate::config::strict_account_settings")]
            settings: AccountSettings,
        },
        ReorderAccounts {
            account_ids: Vec<String>,
        },
        SetGlobalSettings {
            #[serde(deserialize_with = "crate::config::strict_global_settings")]
            settings: GlobalSettings,
        },
        RefreshAccount {
            account_id: String,
        },
        RefreshInventory {
            account_id: String,
        },
        // ! Reads the followed channels now for « Add the channels I follow »; what came of it is
        // the account's `follow_sync`.
        SyncFollows {
            account_id: String,
        },
        ClaimDrop {
            account_id: String,
            drop_instance_id: String,
        },
        SetPassphrase {
            current: Option<String>,
            next: Option<String>,
        },
        Unlock {
            passphrase: String,
        },
        Lock {},
        DismissStarPrompt {},
        DismissWhatsNew {},
        DismissWelcome {},
        PauseAccount {
            account_id: String,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            #[ts(optional)]
            until: Option<Timestamp>,
        },
        PauseAllAccounts {
            #[serde(default, skip_serializing_if = "Option::is_none")]
            #[ts(optional)]
            until: Option<Timestamp>,
        },
        // ! Only this field, never the whole settings object: a caller
        // whose cached copy of the settings is stale (Home Assistant's mining
        // switch, polling on its own schedule) must not resurrect or clobber
        // anything else the dashboard changed since.
        SetAccountMiningEnabled {
            account_id: String,
            enabled: bool,
        },
        // ! Leaves a watched channel for a while, another live one taking its place.
        ChangeChannel {
            account_id: String,
            channel_id: String,
        },
        // ! Betting stopped at its loss limit goes on, its count from nothing.
        ResumeBetting {
            account_id: String,
            login: String,
        },
        // ! A virtual strategy starts again from its first balance, its bets forgotten.
        RestartVirtualStrategy {
            account_id: String,
            login: String,
            strategy_id: String,
        },
        // ! Closes a tip for that account for good: only its « ? » shows it again.
        DismissNotice {
            account_id: String,
            notice: NoticeKey,
        },
        // ! The user's own name for the account; `None` or blank goes back to the platform's.
        SetAccountNickname {
            account_id: String,
            nickname: Option<String>,
        },
        // ! The picture drawn from that seed for the account; `None` goes back to the platform's.
        SetAccountAvatar {
            account_id: String,
            seed: Option<String>,
        },
        CancelAccountSignIn {},
        // ! Revokes the sign-in on kick-alerts.com too; the local sign-in goes
        // even when the site cannot be reached.
        SignOutAccount {},
        // ! This installation's name on kick-alerts.com; `None` or blank goes back to the default.
        SetMinerName {
            name: Option<String>,
        },
    }
}

impl Command {
    // ! Locked, a client may only unlock or lock again: it holds no settings
    // worth saving (`Manager::visible_snapshot`) and must not remove an
    // account without the password.
    pub fn allowed_while_locked(&self) -> bool {
        matches!(self, Self::Unlock { .. } | Self::Lock {})
    }

    // ! Setting, changing or removing the app password, and locking the app,
    // belong to the desktop window: over HTTP, the remote access password
    // would otherwise take the vault over and lock its owner out.
    pub fn manages_vault(&self) -> bool {
        matches!(self, Self::SetPassphrase { .. } | Self::Lock {})
    }
}

// ! By hand: the log redaction only knows some secret shapes, a passphrase or proxy password must never reach `{:?}`.
impl std::fmt::Debug for Command {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CancelImportTokens {} => f.write_str("CancelImportTokens"),
            Self::DismissImportTokens {} => f.write_str("DismissImportTokens"),
            Self::RemoveAccount { account_id } => f
                .debug_struct("RemoveAccount")
                .field("account_id", account_id)
                .finish(),
            Self::SetAccountSettings { account_id, .. } => f
                .debug_struct("SetAccountSettings")
                .field("account_id", account_id)
                .finish_non_exhaustive(),
            Self::ChangeChannel {
                account_id,
                channel_id,
            } => f
                .debug_struct("ChangeChannel")
                .field("account_id", account_id)
                .field("channel_id", channel_id)
                .finish(),
            Self::ResumeBetting { account_id, login } => f
                .debug_struct("ResumeBetting")
                .field("account_id", account_id)
                .field("login", login)
                .finish(),
            Self::RestartVirtualStrategy {
                account_id,
                login,
                strategy_id,
            } => f
                .debug_struct("RestartVirtualStrategy")
                .field("account_id", account_id)
                .field("login", login)
                .field("strategy_id", strategy_id)
                .finish(),
            Self::ReorderAccounts { account_ids } => f
                .debug_struct("ReorderAccounts")
                .field("account_ids", account_ids)
                .finish(),
            Self::SetGlobalSettings { .. } => {
                f.debug_struct("SetGlobalSettings").finish_non_exhaustive()
            }
            Self::RefreshAccount { account_id } => f
                .debug_struct("RefreshAccount")
                .field("account_id", account_id)
                .finish(),
            Self::RefreshInventory { account_id } => f
                .debug_struct("RefreshInventory")
                .field("account_id", account_id)
                .finish(),
            Self::SyncFollows { account_id } => f
                .debug_struct("SyncFollows")
                .field("account_id", account_id)
                .finish(),
            Self::ClaimDrop {
                account_id,
                drop_instance_id,
            } => f
                .debug_struct("ClaimDrop")
                .field("account_id", account_id)
                .field("drop_instance_id", drop_instance_id)
                .finish(),
            Self::SetPassphrase { .. } => f.debug_struct("SetPassphrase").finish_non_exhaustive(),
            Self::Unlock { .. } => f.debug_struct("Unlock").finish_non_exhaustive(),
            Self::Lock {} => f.write_str("Lock"),
            Self::DismissStarPrompt {} => f.write_str("DismissStarPrompt"),
            Self::DismissWhatsNew {} => f.write_str("DismissWhatsNew"),
            Self::DismissWelcome {} => f.write_str("DismissWelcome"),
            Self::SetAccountMiningEnabled {
                account_id,
                enabled,
            } => f
                .debug_struct("SetAccountMiningEnabled")
                .field("account_id", account_id)
                .field("enabled", enabled)
                .finish(),
            Self::DismissNotice { account_id, notice } => f
                .debug_struct("DismissNotice")
                .field("account_id", account_id)
                .field("notice", notice)
                .finish(),
            Self::PauseAccount { account_id, until } => f
                .debug_struct("PauseAccount")
                .field("account_id", account_id)
                .field("until", until)
                .finish(),
            Self::PauseAllAccounts { until } => f
                .debug_struct("PauseAllAccounts")
                .field("until", until)
                .finish(),
            Self::SetAccountNickname {
                account_id,
                nickname,
            } => f
                .debug_struct("SetAccountNickname")
                .field("account_id", account_id)
                .field("nickname", nickname)
                .finish(),
            Self::SetAccountAvatar { account_id, seed } => f
                .debug_struct("SetAccountAvatar")
                .field("account_id", account_id)
                .field("seed", seed)
                .finish(),
            Self::CancelAccountSignIn {} => f.write_str("CancelAccountSignIn"),
            Self::SignOutAccount {} => f.write_str("SignOutAccount"),
            Self::SetMinerName { name } => {
                f.debug_struct("SetMinerName").field("name", name).finish()
            }
        }
    }
}

// ! Who saves the settings, checked against the copy on disk under the
// lock the save holds: a change saved between a check and its write can
// never be undone by a caller allowed less.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingsCaller {
    // ! May change every proxy, notification target and the auto-lock.
    pub admin: bool,
    // ! Reads the proxies and targets (`settings:write`); without it they
    // come blank, and what it sends in their place is the stored value.
    pub sees_secrets: bool,
    // ! May turn on or widen what spends points on its own (bets): `points:write`.
    pub spends_points: bool,
    // ! May turn on claiming Drops on its own: `drops:write`.
    pub claims_drops: bool,
}

impl SettingsCaller {
    pub const ALL: Self = Self {
        admin: true,
        sees_secrets: true,
        spends_points: true,
        claims_drops: true,
    };
}
