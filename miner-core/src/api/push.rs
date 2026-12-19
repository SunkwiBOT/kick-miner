use miner_kit::notifications::BrowserNotice;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::Snapshot;
use crate::events::MinerEvent;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(rename = "ServerMessageType")]
pub enum ServerMessage {
    Snapshot { snapshot: Box<Snapshot> },
    Event { event: Box<MinerEvent> },
    // ! An event the web dashboard shows through the browser's notifications
    // (« Browser notifications » on), right after the event itself.
    Notice { notice: BrowserNotice },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum ServerMessageKind {
    Snapshot,
    Event,
    Notice,
}

impl ServerMessage {
    pub fn kind(&self) -> ServerMessageKind {
        match self {
            Self::Snapshot { .. } => ServerMessageKind::Snapshot,
            Self::Event { .. } => ServerMessageKind::Event,
            Self::Notice { .. } => ServerMessageKind::Notice,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum DesktopEvent {
    Snapshot,
    MinerEvent,
    CloseRequested,
}

impl DesktopEvent {
    pub fn name(self) -> &'static str {
        match self {
            Self::Snapshot => "SNAPSHOT",
            Self::MinerEvent => "MINER_EVENT",
            Self::CloseRequested => "CLOSE_REQUESTED",
        }
    }
}
