use std::borrow::Cow;
use std::sync::LazyLock;

use miner_kit::logs::{LogBuffer, LogLayer, Redactor, Rule};
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::util::TryInitError;

const RULES: [Rule; 2] = [
    // ! Kick's bearer is the whole Sanctum token, `<user id>|<hash>`: the
    // pipe breaks the shared bearer rule before it reaches 20 characters.
    (r"(?i)(bearer)\s+\d+\|[a-z0-9]+", "$1 [redacted]"),
    // ! Kick's session cookie (`kick/auth.rs`'s `kick_session_token`). Nothing
    // logs one; this is a safety net.
    (r"(?i)(bearer\s+)?\bkat_[a-zA-Z0-9_-]+", "[redacted]"),
];

const OWN_TARGETS: [&str; 4] = ["miner_core", "miner_kit", "kick_miner", "kickminer"];

static REDACTOR: LazyLock<Redactor> = LazyLock::new(|| Redactor::new(&RULES));

pub fn redactor() -> &'static Redactor {
    &REDACTOR
}

pub fn redact(text: &str) -> Cow<'_, str> {
    REDACTOR.redact(text)
}

pub fn install<F>(buffer: LogBuffer, file: Option<F>) -> Result<(), TryInitError>
where
    F: for<'a> MakeWriter<'a> + Send + Sync + 'static,
{
    miner_kit::logs::install(&REDACTOR, layer(buffer), file)
}

pub fn layer(buffer: LogBuffer) -> LogLayer {
    LogLayer::new(buffer, &REDACTOR, &OWN_TARGETS)
}
