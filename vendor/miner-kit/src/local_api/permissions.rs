use std::fmt;
use std::str::FromStr;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Permission {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    Read,
    Write,
    Delete,
    // ! Spends something once, on the account's behalf: never in a preset but the admin's.
    Spend,
    Admin,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown permission {0:?}")]
pub struct PermissionError(pub String);

impl Permission {
    pub const ALL: [Self; 13] = [
        Self::AccountsRead,
        Self::AccountsWrite,
        Self::AccountsDelete,
        Self::DropsRead,
        Self::DropsWrite,
        Self::PointsRead,
        Self::PointsWrite,
        Self::PointsRedeem,
        Self::PointsDelete,
        Self::SettingsRead,
        Self::SettingsWrite,
        Self::LogsRead,
        Self::Admin,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AccountsRead => "accounts:read",
            Self::AccountsWrite => "accounts:write",
            Self::AccountsDelete => "accounts:delete",
            Self::DropsRead => "drops:read",
            Self::DropsWrite => "drops:write",
            Self::PointsRead => "points:read",
            Self::PointsWrite => "points:write",
            Self::PointsRedeem => "points:redeem",
            Self::PointsDelete => "points:delete",
            Self::SettingsRead => "settings:read",
            Self::SettingsWrite => "settings:write",
            Self::LogsRead => "logs:read",
            Self::Admin => "admin",
        }
    }

    pub const fn action(self) -> Action {
        match self {
            Self::AccountsRead
            | Self::DropsRead
            | Self::PointsRead
            | Self::SettingsRead
            | Self::LogsRead => Action::Read,
            Self::AccountsWrite | Self::DropsWrite | Self::PointsWrite | Self::SettingsWrite => {
                Action::Write
            }
            Self::PointsRedeem => Action::Spend,
            Self::AccountsDelete | Self::PointsDelete => Action::Delete,
            Self::Admin => Action::Admin,
        }
    }

    const fn bit(self) -> u16 {
        1 << self as u16
    }
}

impl FromStr for Permission {
    type Err = PermissionError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|permission| permission.as_str() == value)
            .ok_or_else(|| PermissionError(value.to_owned()))
    }
}

impl fmt::Display for Permission {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl Serialize for Permission {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Permission {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;

        value.parse().map_err(D::Error::custom)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Permissions(u16);

impl Permissions {
    pub const fn empty() -> Self {
        Self(0)
    }

    pub const fn with(self, permission: Permission) -> Self {
        Self(self.0 | permission.bit())
    }

    pub const fn contains(self, permission: Permission) -> bool {
        self.0 & permission.bit() != 0
    }

    pub const fn allows(self, required: Permission) -> bool {
        self.contains(Permission::Admin) || self.contains(required)
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub fn iter(self) -> impl Iterator<Item = Permission> {
        Permission::ALL
            .into_iter()
            .filter(move |permission| self.contains(*permission))
    }
}

impl FromIterator<Permission> for Permissions {
    fn from_iter<I: IntoIterator<Item = Permission>>(permissions: I) -> Self {
        permissions.into_iter().fold(Self::empty(), Self::with)
    }
}

impl Serialize for Permissions {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.iter())
    }
}

impl<'de> Deserialize<'de> for Permissions {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(Vec::<Permission>::deserialize(deserializer)?
            .into_iter()
            .collect())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Preset {
    ReadOnly,
    Control,
    Admin,
}

impl Preset {
    pub const ALL: [Self; 3] = [Self::ReadOnly, Self::Control, Self::Admin];

    pub fn permissions(self) -> Permissions {
        let granted: &[Action] = match self {
            Self::ReadOnly => &[Action::Read],
            Self::Control => &[Action::Read, Action::Write],
            Self::Admin => &[Action::Admin],
        };

        Permission::ALL
            .into_iter()
            .filter(|permission| granted.contains(&permission.action()))
            .collect()
    }

    pub fn matching(permissions: Permissions) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|preset| preset.permissions() == permissions)
    }
}
