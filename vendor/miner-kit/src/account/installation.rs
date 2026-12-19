use serde::Deserialize;

use crate::install::InstallKind;

// ! What the device sign-in tells of the app, for its activation page. No name
// of the machine, no processor: the system already rides in the user agent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallationInfo {
    pub version: String,
    pub kind: InstallKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String,
    pub display_name: String,
    pub avatar_url: Option<String>,
}
