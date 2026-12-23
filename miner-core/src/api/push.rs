use miner_kit::notifications::BrowserNotice;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::Snapshot;
use crate::events::MinerEvent;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(rename = "ServerMessageType")]
pub enum ServerMessage {
    Snapshot {
        // ! On the dashboard's own channel only, for the patches that follow.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional, type = "number")]
        number: Option<u64>,
        snapshot: Box<Snapshot>,
    },
    // ! What changed since the snapshot sent before, written by `miner_kit::snapshot_patch`.
    SnapshotPatch {
        #[ts(type = "number")]
        from: u64,
        #[ts(type = "number")]
        number: u64,
        #[ts(type = "unknown")]
        patch: serde_json::Value,
    },
    Event {
        event: Box<MinerEvent>,
    },
    // ! An event the web dashboard shows through the browser's notifications
    // (« Browser notifications » on), right after the event itself.
    Notice {
        notice: BrowserNotice,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(repr(enum = name))]
pub enum ServerMessageKind {
    Snapshot,
    SnapshotPatch,
    Event,
    Notice,
}

impl ServerMessage {
    pub fn kind(&self) -> ServerMessageKind {
        match self {
            Self::Snapshot { .. } => ServerMessageKind::Snapshot,
            Self::SnapshotPatch { .. } => ServerMessageKind::SnapshotPatch,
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
    SnapshotPatch,
    MinerEvent,
    CloseRequested,
}

impl DesktopEvent {
    pub fn name(self) -> &'static str {
        match self {
            Self::Snapshot => "SNAPSHOT",
            Self::SnapshotPatch => "SNAPSHOT_PATCH",
            Self::MinerEvent => "MINER_EVENT",
            Self::CloseRequested => "CLOSE_REQUESTED",
        }
    }
}
