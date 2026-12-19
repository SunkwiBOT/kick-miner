use super::*;

pub(super) fn logs_dir(dir: &Path) -> PathBuf {
    dir.join("logs")
}

pub(super) fn init_logging(
    dir: &Path,
    log_buffer: miner_kit::logs::LogBuffer,
) -> Option<tracing_appender::non_blocking::WorkerGuard> {
    let logs = logs_dir(dir);
    let _ = miner_kit::fs::private_dir(&logs);

    // ! An unwritable data folder must reach the startup problem screen, not end the app.
    let (file, guard) = match miner_kit::logs::daily_files(&logs) {
        Ok(file) => {
            let (file, guard) = tracing_appender::non_blocking(file);

            (Some(file), Some(guard))
        }
        Err(_) => (None, None),
    };
    let _ = miner_core::logs::install(log_buffer, file);

    guard
}
