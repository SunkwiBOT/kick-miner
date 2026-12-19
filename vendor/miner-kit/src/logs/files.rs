use std::path::Path;
use std::sync::{Mutex, TryLockError};

use jiff::Timestamp;
use serde::Serialize;

use tracing_appender::rolling::{InitError, RollingFileAppender, Rotation};

pub const LOG_FILES_KEPT: usize = 14;

const LOG_FILE_PREFIX: &str = "miner.log";

pub fn daily_files(dir: &Path) -> std::result::Result<RollingFileAppender, InitError> {
    let files = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix(LOG_FILE_PREFIX)
        .max_log_files(LOG_FILES_KEPT)
        .build(dir)?;

    keep_private(dir);

    Ok(files)
}

// ! The appender creates each new day's file with the default mode: the 0700 folder hides it from other users.
fn keep_private(dir: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };

        for entry in entries.flatten() {
            if entry
                .file_name()
                .to_string_lossy()
                .starts_with(LOG_FILE_PREFIX)
            {
                let _ =
                    std::fs::set_permissions(entry.path(), std::fs::Permissions::from_mode(0o600));
            }
        }
    }

    #[cfg(not(unix))]
    let _ = dir;
}

static FILE_WRITER: Mutex<Option<Box<dyn Send>>> = Mutex::new(None);

#[must_use = "the log file is written to the end when this is dropped"]
pub struct FileWriter(());

impl Drop for FileWriter {
    fn drop(&mut self) {
        close_file_writer();
    }
}

pub fn close_file_writer() {
    drop(take_file_writer());
}

pub fn keep_file_writer(guard: impl Send + 'static) -> FileWriter {
    *crate::sync::locked(&FILE_WRITER) = Some(Box::new(guard));

    FileWriter(())
}

fn take_file_writer() -> Option<Box<dyn Send>> {
    match FILE_WRITER.try_lock() {
        Ok(mut writer) => writer.take(),
        Err(TryLockError::Poisoned(writer)) => writer.into_inner().take(),
        Err(TryLockError::WouldBlock) => None,
    }
}

pub fn log_panics() {
    static HOOK: std::sync::Once = std::sync::Once::new();

    HOOK.call_once(|| {
        let previous = std::panic::take_hook();

        std::panic::set_hook(Box::new(move |info| {
            tracing::error!("panic: {info}");

            // ! With `panic = "abort"` the process ends after this hook: the file writer must flush first.
            if cfg!(panic = "abort") {
                drop(take_file_writer());
            }

            previous(info);
        }));
    });
}

// ! One of the app's own log files, as a browser lists it to download: the desktop app opens the folder instead.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "LogFileType"))]
pub struct LogFile {
    pub name: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub size: u64,
    pub modified: Timestamp,
}

#[derive(Debug, thiserror::Error)]
pub enum LogFileError {
    #[error("no such log file")]
    NotFound,
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

// ! Only the regular files the appender writes, newest first: a link, a folder or any other name
// in the folder is never listed, so never served.
pub fn log_files(dir: &Path) -> std::io::Result<Vec<LogFile>> {
    let mut files = Vec::new();

    // ! No folder yet: the app has written no log.
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(files),
        Err(error) => return Err(error),
    };

    for entry in entries {
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };

        // ! `DirEntry::file_type` does not follow a link: a link named like a log stays out.
        if !name.starts_with(LOG_FILE_PREFIX) || !entry.file_type()?.is_file() {
            continue;
        }

        let metadata = entry.metadata()?;
        let modified = metadata
            .modified()
            .ok()
            .and_then(|time| Timestamp::try_from(time).ok())
            .unwrap_or(Timestamp::UNIX_EPOCH);

        files.push(LogFile {
            name,
            size: metadata.len(),
            modified,
        });
    }

    files.sort_by(|a, b| {
        b.modified
            .cmp(&a.modified)
            .then_with(|| b.name.cmp(&a.name))
    });

    Ok(files)
}

// ! A name is opened only when the listing holds it, so no path, `..` or link reaches past the
// folder; the file is checked again once open, in case it was swapped for something else meanwhile.
pub async fn open_log_file(
    dir: &Path,
    name: &str,
) -> Result<(tokio::fs::File, LogFile), LogFileError> {
    let listed = {
        let dir = dir.to_owned();

        tokio::task::spawn_blocking(move || log_files(&dir))
            .await
            .map_err(std::io::Error::other)??
    };
    let file = listed
        .into_iter()
        .find(|file| file.name == name)
        .ok_or(LogFileError::NotFound)?;
    let path = dir.join(&file.name);

    if !tokio::fs::symlink_metadata(&path).await?.is_file() {
        return Err(LogFileError::NotFound);
    }

    let handle = tokio::fs::File::open(&path).await?;

    if !handle.metadata().await?.is_file() {
        return Err(LogFileError::NotFound);
    }

    Ok((handle, file))
}
