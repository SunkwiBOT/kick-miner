// ! The desktop app's own local API server: the port and the reach the user
// picks, and what its settings section shows. A server answers the local API
// on the dashboard's own address; only the desktop opens a port of its own,
// each app its own default one so both can run side by side.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

// ! Below 1024 a port needs the system's own rights on Linux and macOS.
pub const PORTS: RangeInclusive<u16> = 1024..=u16::MAX;

// ! Who may connect: this computer alone, or every device of the local network.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
pub enum LocalApiReach {
    #[default]
    ThisComputer,
    LocalNetwork,
}

impl LocalApiReach {
    // ! Every address the server listens on: both IP families on the network.
    pub fn listen_ips(self) -> &'static [IpAddr] {
        const THIS_COMPUTER: [IpAddr; 1] = [IpAddr::V4(Ipv4Addr::LOCALHOST)];
        const LOCAL_NETWORK: [IpAddr; 2] = [
            IpAddr::V4(Ipv4Addr::UNSPECIFIED),
            IpAddr::V6(Ipv6Addr::UNSPECIFIED),
        ];

        match self {
            Self::ThisComputer => &THIS_COMPUTER,
            Self::LocalNetwork => &LOCAL_NETWORK,
        }
    }
}

// ! Why the server does not run, told in the user's language by the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(repr(enum = name)))]
pub enum LocalApiServerProblem {
    // ! Another program listens on it already.
    PortInUse,
    // ! The system refuses this program that port.
    PortRefused,
    PortOutOfRange,
    ServerFailed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "ts",
    derive(ts_rs::TS),
    ts(rename = "LocalApiServerStatusType")
)]
pub struct LocalApiServerStatus {
    pub running: bool,
    // ! The addresses a client reaches it at, this computer's first; set while it runs.
    pub urls: Vec<String>,
    // ! The last start that failed, cleared by the next start or stop.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub problem: Option<LocalApiServerProblem>,
    pub port_min: u16,
    pub port_max: u16,
}

impl LocalApiServerStatus {
    pub fn stopped(problem: Option<LocalApiServerProblem>) -> Self {
        Self {
            running: false,
            urls: Vec::new(),
            problem,
            port_min: *PORTS.start(),
            port_max: *PORTS.end(),
        }
    }
}
