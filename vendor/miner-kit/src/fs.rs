use std::io::Write;
use std::path::{Path, PathBuf};

// ! Owner-only from its creation (never readable by another user, even for an
// instant), synced with its folder before this returns. Written beside, then put
// in place whole: a crash leaves no file or the whole one, never an empty key.
// Refuses to replace an existing file: a key file is written once.
pub fn write_private(path: &Path, content: &[u8]) -> std::io::Result<()> {
    let staged = write_staged(path, content)?;
    let placed = place_new(&staged, path);

    // ! A staged file left here is removed by the next write.
    let _ = std::fs::remove_file(&staged);
    placed?;
    sync_parent(path);

    Ok(())
}

// ! A hard link never replaces a file. A filesystem without them (FAT, some
// network shares) gets a rename, which only the data folder's lock keeps from
// racing another writer.
fn place_new(staged: &Path, path: &Path) -> std::io::Result<()> {
    match std::fs::hard_link(staged, path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Err(error),
        Err(_) if std::fs::symlink_metadata(path).is_ok() => {
            Err(std::io::ErrorKind::AlreadyExists.into())
        }
        Err(_) => std::fs::rename(staged, path),
    }
}

// ! `write_private` for a file that changes: written beside it, then renamed
// over it, so a crash leaves the old content or the new one, never half of
// either.
pub fn replace_private(path: &Path, content: &[u8]) -> std::io::Result<()> {
    let staged = write_staged(path, content)?;

    std::fs::rename(&staged, path)?;
    sync_parent(path);

    Ok(())
}

fn write_staged(path: &Path, content: &[u8]) -> std::io::Result<PathBuf> {
    let mut staged = path.as_os_str().to_owned();

    staged.push(".tmp");

    let staged = PathBuf::from(staged);

    match std::fs::remove_file(&staged) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }

    let mut options = std::fs::OpenOptions::new();

    options.write(true).create_new(true);

    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;

        options.mode(0o600);
    }

    let mut file = options.open(&staged)?;

    file.write_all(content)?;
    file.sync_all()?;

    Ok(staged)
}

// ! Opened for writing: Windows flushes only a handle that may write.
pub(crate) fn sync_file(path: &Path) -> std::io::Result<()> {
    std::fs::OpenOptions::new()
        .write(true)
        .open(path)?
        .sync_all()
}

// ! Best effort: Windows opens no folder as a file, and its renames are
// durable without it.
pub(crate) fn sync_dir(dir: &Path) {
    let _ = std::fs::File::open(dir).and_then(|dir| dir.sync_all());
}

pub(crate) fn sync_parent(path: &Path) {
    if let Some(dir) = path.parent() {
        sync_dir(dir);
    }
}

// ! A folder another user owns (a mount shared on purpose) keeps its mode:
// only its owner may change it.
pub fn private_dir(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
    }

    Ok(())
}

pub(crate) fn private_file(path: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    }
    #[cfg(not(unix))]
    let _ = path;

    Ok(())
}

pub const DATA_LOCK_FILE: &str = "miner.lock";

#[derive(Debug, thiserror::Error)]
pub enum DataDirLockError {
    #[error("another process already uses the data folder {}", .0.display())]
    Held(PathBuf),
    #[error("the data folder could not be locked: {0}")]
    Io(#[from] std::io::Error),
}

// ! One process per data folder: two would each keep their own copy of the
// local API tokens (a revocation in one never reaching the other) and mine
// the same accounts twice. An OS lock on the open file (`flock`,
// `LockFileEx`), never a pid file: the system releases it the moment the
// process ends, killed or crashed included, so a restart always gets it.
#[derive(Debug)]
pub struct DataDirLock {
    _file: std::fs::File,
}

// ! A filesystem that keeps no locks (some network shares) still opens:
// refusing it would stop the miner for good on a folder no one else uses.
pub fn lock_data_dir(dir: &Path) -> Result<DataDirLock, DataDirLockError> {
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join(DATA_LOCK_FILE))?;

    match file.try_lock() {
        Ok(()) => {}
        Err(std::fs::TryLockError::WouldBlock) => {
            return Err(DataDirLockError::Held(dir.to_owned()));
        }
        Err(std::fs::TryLockError::Error(error)) => {
            tracing::warn!(%error, "the data folder cannot be locked here: run one miner at a time on it");
        }
    }

    Ok(DataDirLock { _file: file })
}
