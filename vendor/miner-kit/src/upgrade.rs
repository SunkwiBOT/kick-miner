// ! A copy of the data folder taken once, before a version with a newer major
// first opens it: the way back to the older version, with its database, its keys
// and its other files. Kept inside the folder, so a Docker or Home Assistant
// volume keeps it too, for `BACKUP_KEPT_DAYS`: it holds the older version's data
// as it was, secrets unsealed included.

use std::path::{Path, PathBuf};

use jiff::civil::Date;
use rusqlite::Connection;
use semver::Version;

pub const BACKUPS_DIR: &str = "backups";
pub const BACKUP_KEPT_DAYS: i32 = 30;

// ! Files the database's own copy stands for: never copied as they are on disk.
const DATABASE_SUFFIXES: [&str; 4] = ["", "-wal", "-shm", "-journal"];

#[derive(Debug, thiserror::Error)]
pub enum BackupError {
    #[error("the database could not be copied: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("the data folder could not be copied: {0}")]
    Files(#[from] std::io::Error),
}

pub fn needs_backup(stored: &str, running: &str) -> bool {
    match (Version::parse(stored), Version::parse(running)) {
        (Ok(stored), Ok(running)) => running.major > stored.major,
        _ => false,
    }
}

// ! `database` is the open connection to `dir`'s `database_file`, before anything
// changed it: its copy is a consistent one, in a single file. A folder already
// there (a start that stopped before the new version recorded itself) is kept as it
// is. The lock file is the running process's, never the older version's data. The
// copy is on the disk before this returns: the change it guards comes right after.
pub fn back_up_before_major(
    dir: &Path,
    database: &Connection,
    database_file: &str,
    stored: &str,
    running: &str,
) -> Result<Option<PathBuf>, BackupError> {
    let today = jiff::Zoned::now().date();

    // ! Only once the folder is this major's: a start that refused the older
    // version's data leaves every copy of it in place.
    if !needs_backup(stored, running) {
        remove_expired_backups(dir, today);

        return Ok(None);
    }

    let backups = dir.join(BACKUPS_DIR);
    let name = format!("{stored}-{today}");
    let backup = backups.join(&name);

    if backup.exists() {
        return Ok(Some(backup));
    }

    let staged = backups.join(format!("{name}.partial"));

    if staged.exists() {
        std::fs::remove_dir_all(&staged)?;
    }

    crate::fs::private_dir(&backups)?;
    crate::fs::private_dir(&staged)?;
    database.execute(
        "VACUUM INTO ?1",
        [staged.join(database_file).to_string_lossy().as_ref()],
    )?;

    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let is_database = DATABASE_SUFFIXES
            .iter()
            .any(|suffix| name.to_string_lossy() == format!("{database_file}{suffix}"));

        if entry.file_type()?.is_file() && !is_database && name != crate::fs::DATA_LOCK_FILE {
            std::fs::copy(entry.path(), staged.join(&name))?;
        }
    }

    // ! Owner-only whatever mode the older version gave its files: the copy holds its keys.
    for entry in std::fs::read_dir(&staged)? {
        let path = entry?.path();

        crate::fs::private_file(&path)?;
        crate::fs::sync_file(&path)?;
    }

    crate::fs::sync_dir(&staged);
    std::fs::rename(&staged, &backup)?;
    crate::fs::sync_dir(&backups);
    tracing::warn!(
        "version {running} opens a data folder last used by version {stored}: a copy of it, unencrypted, is kept in {} for {BACKUP_KEPT_DAYS} days",
        backup.display()
    );

    Ok(Some(backup))
}

// ! A copy is named `<version>-<date taken>`; any other folder there is left alone.
pub fn remove_expired_backups(dir: &Path, today: Date) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir.join(BACKUPS_DIR)) else {
        return Vec::new();
    };
    let mut removed = Vec::new();

    for entry in entries.flatten() {
        let Some(taken) = entry.file_name().to_str().and_then(backup_date) else {
            continue;
        };

        if (today - taken).get_days() < BACKUP_KEPT_DAYS {
            continue;
        }

        let path = entry.path();

        match std::fs::remove_dir_all(&path) {
            Ok(()) => {
                tracing::info!(
                    "removed {}, the copy of an older version's data taken on {taken}",
                    path.display()
                );
                removed.push(path);
            }
            Err(error) => {
                tracing::warn!("could not remove {}: {error}", path.display());
            }
        }
    }

    removed
}

fn backup_date(name: &str) -> Option<Date> {
    let split = name.len().checked_sub(10)?;
    let (version, date) = (name.get(..split)?, name.get(split..)?);

    version.strip_suffix('-').filter(|v| !v.is_empty())?;
    date.parse().ok()
}
