use std::net::IpAddr;

use ipnet::IpNet;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0:?} is neither an IP address nor a CIDR range")]
pub struct AllowlistError(pub String);

// ! Empty allows every address.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IpAllowlist(Vec<IpNet>);

impl IpAllowlist {
    pub fn parse<'a>(entries: impl IntoIterator<Item = &'a str>) -> Result<Self, AllowlistError> {
        entries
            .into_iter()
            .map(parse_entry)
            .collect::<Result<_, _>>()
            .map(Self)
    }

    pub fn entries(&self) -> &[IpNet] {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn allows(&self, ip: IpAddr) -> bool {
        let ip = ip.to_canonical();

        self.0.is_empty() || self.0.iter().any(|range| range.contains(&ip))
    }
}

fn parse_entry(entry: &str) -> Result<IpNet, AllowlistError> {
    let trimmed = entry.trim();

    if let Ok(range) = trimmed.parse::<IpNet>() {
        return Ok(canonical(range).trunc());
    }

    trimmed
        .parse::<IpAddr>()
        .map(|ip| IpNet::from(ip.to_canonical()))
        .map_err(|_| AllowlistError(entry.to_owned()))
}

// ! An IPv4-mapped range (`::ffff:10.0.0.0/104`) is stored as its IPv4 form,
// which is what `allows` compares after canonicalizing the client address.
fn canonical(range: IpNet) -> IpNet {
    match range {
        IpNet::V6(v6) => match (v6.addr().to_ipv4_mapped(), v6.prefix_len().checked_sub(96)) {
            (Some(v4), Some(prefix)) => IpNet::new(v4.into(), prefix).unwrap_or(range),
            _ => range,
        },
        IpNet::V4(_) => range,
    }
}

impl Serialize for IpAllowlist {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.0.iter().map(ToString::to_string))
    }
}

impl<'de> Deserialize<'de> for IpAllowlist {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let entries = Vec::<String>::deserialize(deserializer)?;

        Self::parse(entries.iter().map(String::as_str)).map_err(serde::de::Error::custom)
    }
}
