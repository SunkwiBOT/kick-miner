pub mod auth;
pub mod channels;
pub mod chat;
pub mod drops;
pub mod gamification;
pub mod http;
pub mod points;
pub mod predictions;
pub mod settings;
pub mod types;
pub mod viewer_socket;

pub use http::{KickClient, KickHttp};

pub const KICK_ORIGIN: &str = "https://kick.com";
pub const WEB_ORIGIN: &str = "https://web.kick.com";
pub const WEBSOCKETS_ORIGIN: &str = "https://websockets.kick.com";
pub const VIEWER_SOCKET_URL: &str = "wss://websockets.kick.com/viewer/v1/connect";

// ! Kick's web client sends it on (almost) every request, with this literal
// value: a years-old, effectively public constant, not an account secret.
pub const X_CLIENT_TOKEN: &str = "e1393935a959b4020a4491574f6490129f678acdaa92760471263db43487f823";
