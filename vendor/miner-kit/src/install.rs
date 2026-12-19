use serde::{Deserialize, Serialize};

// ! How a miner copy runs, which also says how it updates. The same lowercase value is what
// the product API reads, in the user agent and in the device sign-in's `installation_kind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
pub enum InstallKind {
    WindowsInstaller,
    WindowsPortable,
    MacosApp,
    LinuxAppimage,
    LinuxDeb,
    LinuxRpm,
    Docker,
    HomeAssistant,
    Server,
}

impl InstallKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::WindowsInstaller => "windows-installer",
            Self::WindowsPortable => "windows-portable",
            Self::MacosApp => "macos-app",
            Self::LinuxAppimage => "linux-appimage",
            Self::LinuxDeb => "linux-deb",
            Self::LinuxRpm => "linux-rpm",
            Self::Docker => "docker",
            Self::HomeAssistant => "home-assistant",
            Self::Server => "server",
        }
    }

    pub const fn is_server(self) -> bool {
        matches!(self, Self::Docker | Self::HomeAssistant | Self::Server)
    }
}

// ! The format the product API parses: `<App>/<version> (<kind>; <os>; +<repository>)`, the
// system named the way Rust's `std::env::consts` does. Never the processor nor the machine's name.
pub fn user_agent(app: &str, version: &str, kind: InstallKind, repository: &str) -> String {
    format!(
        "{app}/{version} ({}; {}; +{repository})",
        kind.as_str(),
        std::env::consts::OS
    )
}
