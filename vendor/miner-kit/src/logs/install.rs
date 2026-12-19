use tracing_subscriber::fmt::{self, MakeWriter};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::{SubscriberInitExt, TryInitError};
use tracing_subscriber::EnvFilter;

use super::{LogLayer, Redacted, Redactor};

// ! `RUST_LOG` replaces it.
const DEFAULT_FILTER: &str = "info,hyper=warn,reqwest=warn";

// ! Every line to the console and to the daily files when the app could
// open them, the app's own to its log buffer (`layer`), each redacted first.
pub fn install<F>(
    redactor: &'static Redactor,
    layer: LogLayer,
    file: Option<F>,
) -> Result<(), TryInitError>
where
    F: for<'a> MakeWriter<'a> + Send + Sync + 'static,
{
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(DEFAULT_FILTER)))
        .with(
            fmt::layer()
                .with_target(false)
                .with_writer(Redacted::new(std::io::stdout, redactor)),
        )
        .with(file.map(|file| {
            fmt::layer()
                .with_ansi(false)
                .with_writer(Redacted::new(file, redactor))
        }))
        .with(layer)
        .try_init()
}
