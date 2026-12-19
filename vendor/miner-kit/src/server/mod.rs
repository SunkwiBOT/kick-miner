// ! The parts of the miners' web server that depend on no miner: admission,
// sessions, sign-in throttling, the frame-ancestors setting, the built
// page, the live snapshot feed, Home Assistant Supervisor discovery and,
// with the `axum` feature, the dashboard's front door (`gate`) and its push
// channel (`push`).

pub mod access;
pub mod attempts;
pub mod feed;
pub mod framing;
#[cfg(feature = "axum")]
pub mod gate;
pub mod page;
#[cfg(feature = "axum")]
pub mod push;
pub mod sessions;
pub mod supervisor;
