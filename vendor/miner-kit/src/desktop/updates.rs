// ! The desktop updater: the update a check found is kept, it is the one
// downloaded and installed, so only the version the user was shown and
// confirmed is ever installed. Each app's commands call these functions.

use std::future::Future;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use base64::Engine;
use serde::Serialize;
use tauri::utils::config::BundleType;
use tauri::{AppHandle, Emitter, Manager, Runtime};
use tauri_plugin_updater::{Update, Updater, UpdaterExt};

use super::DesktopState;
use crate::install::InstallKind;
use crate::requests::{
    address_target, url_target, Failure, Pending, RequestFailure, RequestKind, RequestLog,
};
use crate::updates::{
    latest_release_url, on_schedule, AvailableUpdate, ReleaseNotes, UpdateAnnouncement,
    UpdateSchedule,
};

pub const UPDATE_PROGRESS_EVENT: &str = "UPDATE_PROGRESS";
pub const UPDATE_AVAILABLE_EVENT: &str = "UPDATE_AVAILABLE";

const PROGRESS_STEP_BYTES: u64 = 1024 * 1024;
const CHECK_TIMEOUT: Duration = Duration::from_secs(30);
const STALL_TIMEOUT: Duration = Duration::from_secs(30);

// ! Matches the extra platform key the release workflow adds to `latest.json` for the
// portable Windows copy of each architecture, signed the same way as every other published
// asset. `ARCH` names x86-64 and ARM64 the way the updater's own keys do.
fn portable_target() -> String {
    format!("windows-{}-portable", std::env::consts::ARCH)
}

// ! The NSIS installer leaves its uninstaller beside the executable; a portable copy has none.
const PORTABLE_MARKER: &str = "uninstall.exe";

// ! The flag a freshly swapped-in exe is launched with to prove it can start at all, without
// opening a window, taking the single-instance lock, or touching the vault: it exits
// immediately, before any of that runs, so the check never collides with the instance still
// running under the old (now `.update-old`) executable.
pub const SELFTEST_ARG: &str = "--update-selftest";
// ! A fresh exe may still be scanned by antivirus software on its first launch; the self-test
// deadline allows for that instead of only the time a plain process start takes.
const SELFTEST_TIMEOUT: Duration = Duration::from_secs(15);

// ! Why an update step was refused, mapped to the app's own error codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    NotSupported,
    NotFound,
    Network,
    SignatureRefused,
    InstallFailed,
}

// ! The app's state as the updater sees it: its error type, its request
// journal and request kinds, and where a found or failed version is kept.
pub trait UpdaterApp: DesktopState {
    type Kind: RequestKind;
    type Error: Send + 'static;

    const REPOSITORY_URL: &'static str;
    const CHECK: Self::Kind;
    const DOWNLOAD: Self::Kind;

    fn refused(refusal: Refusal) -> Self::Error;

    // ! Installing stops the accounts and restarts the app: only someone who
    // typed the app password may ask.
    fn unlocked(&self) -> impl Future<Output = Result<(), Self::Error>> + Send;

    fn requests(&self) -> &RequestLog<Self::Kind>;

    fn update_checked(&self);

    fn clear_update(&self);

    // ! Errors are the app's to log; an unannounced version counts as known.
    fn announce_update(&self, update: &AvailableUpdate) -> UpdateAnnouncement;

    fn take_failed_update(&self) -> Option<String>;

    fn note_failed_update(&self, version: &str);
}

#[derive(Default)]
pub struct FoundUpdate(Mutex<Option<Found>>);

struct Found {
    update: Update,
    info: AvailableUpdate,
    first: bool,
}

struct Recorded {
    info: AvailableUpdate,
    announcement: UpdateAnnouncement,
}

#[derive(Clone, Serialize)]
pub struct FailedUpdateDto {
    pub version: String,
}

#[derive(Clone, Serialize)]
pub struct UpdateProgressDto {
    pub downloaded: u64,
    pub total: Option<u64>,
}

#[derive(Default)]
pub struct PendingUpdate(Mutex<Option<DownloadedUpdate>>);

struct DownloadedUpdate {
    update: Update,
    bytes: Vec<u8>,
}

struct UpdaterFailure(String);

impl RequestFailure for UpdaterFailure {
    fn failure(&self) -> Failure {
        Failure::Network(Some(format!("network error: {}", self.0)))
    }
}

// ! Only once the core runs, and only unlocked.
pub async fn may_update<S: UpdaterApp>(state: Option<&S>) -> Result<(), S::Error> {
    let state = state.ok_or_else(|| S::refused(Refusal::NotSupported))?;

    state.unlocked().await
}

async fn unlocked<S: UpdaterApp, R: Runtime>(app: &AppHandle<R>) -> Result<(), S::Error> {
    may_update(app.try_state::<S>().as_deref()).await
}

// ! The notes of every skipped version when GitHub lists them, else those of `latest.json`.
async fn describe<S: UpdaterApp, R: Runtime>(
    app: &AppHandle<R>,
    update: &Update,
) -> AvailableUpdate {
    let latest_notes = update.body.as_deref();

    match (
        app.try_state::<S>(),
        app.try_state::<ReleaseNotes<S::Kind>>(),
    ) {
        (Some(state), Some(notes)) => {
            notes
                .describe(state.requests(), &update.version, latest_notes)
                .await
        }
        _ => AvailableUpdate::new(update.version.clone(), latest_notes),
    }
}

fn installed_beside(dir: &Path) -> bool {
    dir.join(PORTABLE_MARKER).exists()
}

// ! The bundler stamps the executable of each Linux package with its bundle type, the same
// stamp the updater reads to pick the package it installs. On Windows the installer and the
// portable copy ship the same stamped executable, so only the uninstaller tells them apart.
// An unstamped Linux build (run from a checkout) is one the updater replaces like an
// AppImage, hence its kind.
fn desktop_kind(os: &str, bundle: Option<BundleType>, installer_beside: bool) -> InstallKind {
    match os {
        "windows" if installer_beside => InstallKind::WindowsInstaller,
        "windows" => InstallKind::WindowsPortable,
        "macos" => InstallKind::MacosApp,
        _ => match bundle {
            Some(BundleType::Deb) => InstallKind::LinuxDeb,
            Some(BundleType::Rpm) => InstallKind::LinuxRpm,
            _ => InstallKind::LinuxAppimage,
        },
    }
}

static INSTALL_KIND: LazyLock<InstallKind> = LazyLock::new(|| {
    // ! An executable that cannot be located counts as installed: the portable path
    // would rewrite a file next to an unknown path.
    let installer_beside = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(installed_beside))
        .unwrap_or(true);

    desktop_kind(
        std::env::consts::OS,
        tauri::utils::platform::bundle_type(),
        installer_beside,
    )
});

pub fn install_kind() -> InstallKind {
    *INSTALL_KIND
}

fn portable() -> bool {
    install_kind() == InstallKind::WindowsPortable
}

// ! The files a portable update writes beside the exe end in these, after a random part only an
// update makes: `<name>.<16 hex>.update-new` the download, `<name>.<16 hex>.update-old` the
// previous exe. Nothing else beside the exe is ever theirs, a `<name>.bak` the user keeps included.
const UPDATE_NEW: &str = "update-new";
const UPDATE_OLD: &str = "update-old";
const UPDATE_NONCE_BYTES: usize = 8;

fn update_file(exe_path: &Path, nonce: &str, kind: &str) -> PathBuf {
    sibling(exe_path, &format!("{nonce}.{kind}"))
}

fn is_update_leftover(exe_name: &str, candidate: &str) -> bool {
    let Some(rest) = candidate
        .strip_prefix(exe_name)
        .and_then(|rest| rest.strip_prefix('.'))
    else {
        return false;
    };
    let Some((nonce, kind)) = rest.split_once('.') else {
        return false;
    };

    nonce.len() == UPDATE_NONCE_BYTES * 2
        && nonce
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
        && (kind == UPDATE_NEW || kind == UPDATE_OLD)
}

// ! A good portable update leaves the previous exe beside the new one: Windows would not let the
// install that just ran delete it (still mapped as the running process's own image), so the
// removal waits for the next start, once the new executable itself is the one running. Only an
// update's own files go; one still mapped by a copy of the app still running stays.
pub fn cleanup_stale_backup() {
    if !portable() {
        return;
    }

    let Ok(exe_path) = std::env::current_exe() else {
        tracing::warn!("could not resolve the current executable to clean up its update backup");
        return;
    };
    let (Some(dir), Some(exe_name)) = (
        exe_path.parent(),
        exe_path.file_name().and_then(|name| name.to_str()),
    ) else {
        return;
    };
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };

    for entry in entries.flatten() {
        let name = entry.file_name();

        if !name
            .to_str()
            .is_some_and(|name| is_update_leftover(exe_name, name))
        {
            continue;
        }

        if let Err(error) = std::fs::remove_file(entry.path()) {
            tracing::debug!("a previous update's file could not be removed yet: {error}");
        }
    }
}

fn updater<S: UpdaterApp, R: Runtime>(app: &AppHandle<R>) -> Result<Updater, S::Error> {
    let handle = app.clone();

    let mut builder = app
        .updater_builder()
        .timeout(CHECK_TIMEOUT)
        .configure_client(|client| client.read_timeout(STALL_TIMEOUT))
        // ! Windows only: the plugin starts the installer, then ends the process
        // itself, past `RunEvent::Exit`. The accounts stop here first, like on every other way out.
        .on_before_exit(move || {
            tauri::async_runtime::block_on(super::stop_miner::<S, R>(&handle));
            handle.cleanup_before_exit();
            crate::logs::close_file_writer();
        });
    if portable() {
        builder = builder.target(portable_target());
    }
    builder.build().map_err(|error| {
        tracing::warn!("the updater is unavailable: {error}");
        S::refused(Refusal::NotSupported)
    })
}

fn recorded<S: UpdaterApp, R: Runtime>(
    app: &AppHandle<R>,
    kind: S::Kind,
    target: String,
) -> Option<Pending<S::Kind>> {
    app.try_state::<S>().map(|state| {
        state
            .requests()
            .start(kind, target)
            .method(&reqwest::Method::GET)
    })
}

fn finished<K: RequestKind, T>(
    request: Option<Pending<K>>,
    outcome: &Result<T, tauri_plugin_updater::Error>,
) {
    match (request, outcome) {
        (Some(pending), Ok(_)) => pending.succeeded(None),
        (Some(pending), Err(error)) => pending.failed(&UpdaterFailure(error.to_string())),
        (None, _) => {}
    }
}

// ! A missing `windows-<arch>-portable` key in `latest.json` means this release predates the
// portable self-update path (or its asset upload failed): surfaced as unsupported instead of a
// generic network failure.
fn portable_update_error(error: &tauri_plugin_updater::Error) -> Refusal {
    if portable() && matches!(error, tauri_plugin_updater::Error::TargetNotFound(_)) {
        return Refusal::NotSupported;
    }
    Refusal::Network
}

async fn find_update<S: UpdaterApp, R: Runtime>(
    app: &AppHandle<R>,
) -> Result<Option<Update>, S::Error> {
    let updater = updater::<S, R>(app)?;
    let request = recorded::<S, R>(
        app,
        S::CHECK,
        address_target(&latest_release_url(S::REPOSITORY_URL)),
    );
    let found = updater.check().await;

    finished(request, &found);

    found.map_err(|error| {
        tracing::info!("the update check failed: {error}");
        S::refused(portable_update_error(&error))
    })
}

async fn record<S: UpdaterApp, R: Runtime>(
    app: &AppHandle<R>,
    update: Option<Update>,
) -> Option<Recorded> {
    let state = app.try_state::<S>();

    if let Some(state) = &state {
        state.update_checked();
    }

    let info = match &update {
        Some(update) => Some(describe::<S, R>(app, update).await),
        None => None,
    };
    let found = app.state::<FoundUpdate>();
    let mut found = crate::sync::locked(&found.0);

    let (Some(update), Some(info)) = (update, info) else {
        *found = None;

        if let Some(state) = &state {
            state.clear_update();
        }

        return None;
    };

    let announcement = state.map_or(UpdateAnnouncement::Known, |state| {
        state.announce_update(&info)
    });
    let announced = announcement == UpdateAnnouncement::New;
    let known_first = found
        .as_ref()
        .is_some_and(|known| known.first && known.update.version == update.version);

    if announced {
        tracing::info!(
            "version {} is available (installed: {})",
            update.version,
            update.current_version
        );
    }

    *found = Some(Found {
        update,
        info: info.clone(),
        first: announced || known_first,
    });

    Some(Recorded { info, announcement })
}

pub async fn check_for_update<S: UpdaterApp, R: Runtime>(
    app: &AppHandle<R>,
) -> Result<Option<AvailableUpdate>, S::Error> {
    unlocked::<S, R>(app).await?;

    let update = find_update::<S, R>(app).await?;

    Ok(record::<S, R>(app, update)
        .await
        .map(|recorded| recorded.info))
}

// ! The window asks when it opens: the check at start may end before it listens
// to `UPDATE_AVAILABLE_EVENT`. Allowed while locked: the lock screen only says a
// version exists, with nothing to install.
pub fn found_update(found: &FoundUpdate) -> Option<AvailableUpdate> {
    crate::sync::locked(&found.0)
        .as_ref()
        .filter(|found| found.first)
        .map(|found| found.info.clone())
}

pub fn take_failed_update<S: UpdaterApp, R: Runtime>(
    app: &AppHandle<R>,
) -> Option<FailedUpdateDto> {
    app.try_state::<S>()?
        .take_failed_update()
        .map(|version| FailedUpdateDto { version })
}

async fn check_in_background<S: UpdaterApp, R: Runtime, F: Future<Output = ()>>(
    app: &AppHandle<R>,
    remind: &impl Fn(AvailableUpdate) -> F,
) -> bool {
    let Ok(update) = find_update::<S, R>(app).await else {
        return false;
    };

    let Some(recorded) = record::<S, R>(app, update).await else {
        return true;
    };

    match recorded.announcement {
        UpdateAnnouncement::New => {
            let _ = app.emit(UPDATE_AVAILABLE_EVENT, recorded.info);
        }
        UpdateAnnouncement::Reminder => remind(recorded.info).await,
        UpdateAnnouncement::Known => {}
    }

    true
}

// ! `remind` tells a version found again at the first check since the app
// started (a desktop notification, when the app's settings want one).
pub async fn check_regularly<S: UpdaterApp, R: Runtime, F: Future<Output = ()>>(
    app: AppHandle<R>,
    schedule: &impl UpdateSchedule,
    remind: impl Fn(AvailableUpdate) -> F,
) {
    on_schedule(schedule, || check_in_background::<S, R, F>(&app, &remind)).await;
}

fn signature_refused(error: &tauri_plugin_updater::Error) -> bool {
    use tauri_plugin_updater::Error;

    matches!(
        error,
        Error::Minisign(_)
            | Error::Base64(_)
            | Error::SignatureUtf8(_)
            | Error::SignedVersionMismatch { .. }
            | Error::MissingSignedVersion
    )
}

pub async fn download_update<S: UpdaterApp, R: Runtime>(
    app: &AppHandle<R>,
    found: &FoundUpdate,
    pending: &PendingUpdate,
) -> Result<AvailableUpdate, S::Error> {
    unlocked::<S, R>(app).await?;

    let (update, info) = crate::sync::locked(&found.0)
        .as_ref()
        .map(|found| (found.update.clone(), found.info.clone()))
        .ok_or_else(|| S::refused(Refusal::NotFound))?;
    let version = update.version.clone();

    tracing::info!("downloading version {version}");

    let emitter = app.clone();
    let mut downloaded: u64 = 0;
    let mut pushed: Option<u64> = None;
    let request = recorded::<S, R>(app, S::DOWNLOAD, url_target(&update.download_url));
    let bytes = update
        .download(
            move |chunk, total| {
                downloaded += chunk as u64;

                let step = match total {
                    Some(total) if total > 0 => downloaded * 100 / total,
                    _ => downloaded / PROGRESS_STEP_BYTES,
                };

                if pushed != Some(step) {
                    pushed = Some(step);
                    let _ = emitter.emit(
                        UPDATE_PROGRESS_EVENT,
                        UpdateProgressDto { downloaded, total },
                    );
                }
            },
            || {},
        )
        .await;

    finished(request, &bytes);

    let bytes = bytes.map_err(|error| {
        if signature_refused(&error) {
            tracing::error!(
                "the download of version {version} does not match its signature: {error}"
            );

            return S::refused(Refusal::SignatureRefused);
        }

        tracing::warn!("the update download failed: {error}");
        S::refused(Refusal::Network)
    })?;

    *crate::sync::locked(&pending.0) = Some(DownloadedUpdate { update, bytes });

    Ok(info)
}

// ! Never returns on success: the app restarts on the new version.
pub async fn apply_update<S: UpdaterApp, R: Runtime>(
    app: &AppHandle<R>,
    pending: &PendingUpdate,
    version: String,
) -> Result<(), S::Error> {
    unlocked::<S, R>(app).await?;

    let downloaded = {
        let mut slot = crate::sync::locked(&pending.0);

        match slot.as_ref() {
            Some(candidate) if candidate.update.version == version => slot.take(),
            _ => None,
        }
    }
    .ok_or_else(|| S::refused(Refusal::NotFound))?;

    tracing::info!("installing version {version}");

    let app_for_install = app.clone();

    // ! Off the async workers: the Windows hook above blocks on stopping the
    // accounts, which an async worker thread is not allowed to do; the portable
    // swap and its self-test launch a child process and wait on it the same way.
    let installed = if portable() {
        match tauri::async_runtime::spawn_blocking(move || {
            let exe_path = std::env::current_exe().map_err(|error| {
                tracing::warn!("the current executable could not be resolved: {error}");
                Refusal::InstallFailed
            })?;
            install_portable_update(
                &app_for_install,
                &exe_path,
                &downloaded.bytes,
                &downloaded.update.signature,
            )
        })
        .await
        {
            Ok(result) => result,
            Err(error) => {
                tracing::warn!("the update could not be installed: {error}");
                Err(Refusal::InstallFailed)
            }
        }
    } else {
        match tauri::async_runtime::spawn_blocking(move || {
            downloaded.update.install(&downloaded.bytes)
        })
        .await
        {
            Ok(result) => result.map_err(|error| {
                if signature_refused(&error) {
                    tracing::error!("version {version} does not match its signature: {error}");

                    return Refusal::SignatureRefused;
                }

                tracing::warn!("the update could not be installed: {error}");
                Refusal::InstallFailed
            }),
            Err(error) => {
                tracing::warn!("the update could not be installed: {error}");
                Err(Refusal::InstallFailed)
            }
        }
    };

    if let Err(refusal) = installed {
        // ! The Windows hook may have stopped the accounts before the installer
        // failed to start; restarting on the current version brings them back.
        if super::miner_stopped::<S, R>(app) {
            if let Some(state) = app.try_state::<S>() {
                state.note_failed_update(&version);
            }

            app.restart();
        }

        return Err(S::refused(refusal));
    }

    // ! Elsewhere the new files are in place and this process still runs: the
    // accounts stop now, then the new version starts.
    super::stop_miner::<S, R>(app).await;
    tracing::info!("restarting on version {version}");
    app.restart();
}

fn updater_pubkey<R: Runtime>(app: &AppHandle<R>) -> Option<String> {
    app.config()
        .plugins
        .0
        .get("updater")?
        .get("pubkey")?
        .as_str()
        .map(str::to_owned)
}

fn decode_minisign_text(value: &str) -> Option<String> {
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(value)
        .ok()?;
    String::from_utf8(decoded).ok()
}

// ! Re-checks the already-downloaded bytes against the app's own updater public key right
// before they replace the running executable. `Update::download` already verified the same
// signature once; this is the last gate before an action this process cannot undo on itself.
fn verify_minisign(data: &[u8], signature_b64: &str, pubkey_b64: &str) -> bool {
    let Some(pubkey_text) = decode_minisign_text(pubkey_b64) else {
        return false;
    };
    let Some(signature_text) = decode_minisign_text(signature_b64) else {
        return false;
    };
    let Ok(public_key) = minisign_verify::PublicKey::decode(&pubkey_text) else {
        return false;
    };
    let Ok(signature) = minisign_verify::Signature::decode(&signature_text) else {
        return false;
    };
    public_key.verify(data, &signature, true).is_ok()
}

fn sibling(exe_path: &Path, suffix: &str) -> PathBuf {
    let mut name = exe_path.file_name().unwrap_or_default().to_os_string();
    name.push(".");
    name.push(suffix);
    exe_path.with_file_name(name)
}

// ! Created, never opened over an existing file.
fn write_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
    use std::io::Write;

    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;

    file.write_all(bytes)?;
    file.sync_all()
}

// ! Windows allows renaming a file still mapped by the running process, just not overwriting it
// in place, so the live exe is moved aside before the verified replacement takes its spot; a
// failed swap restores it immediately so the app is never left without an executable.
fn replace_exe(exe_path: &Path, backup_path: &Path, temp_path: &Path) -> io::Result<()> {
    std::fs::rename(exe_path, backup_path)?;
    if let Err(error) = std::fs::rename(temp_path, exe_path) {
        if let Err(restore_error) = restore_backup(exe_path, backup_path) {
            tracing::error!("the previous executable could not be restored: {restore_error}");
        }
        return Err(error);
    }
    Ok(())
}

fn restore_backup(exe_path: &Path, backup_path: &Path) -> io::Result<()> {
    std::fs::rename(backup_path, exe_path)
}

// ! Undoes a swap that already put the new exe in place: the file that failed its self-test is
// discarded (nothing holds it open yet, since it never ran far enough to start) and the previous
// build backed up by `replace_exe` takes its spot back.
fn rollback_failed_start(exe_path: &Path, backup_path: &Path) -> io::Result<()> {
    std::fs::remove_file(exe_path)?;
    restore_backup(exe_path, backup_path)
}

// ! A signature check only proves the bytes were signed, not that the resulting executable can
// actually run on this machine (corrupt download, missing runtime dependency, antivirus
// quarantine): this is the last chance to catch that before the user is asked to restart into it.
fn verify_exe_starts(exe_path: &Path) -> bool {
    let Ok(mut child) = Command::new(exe_path).arg(SELFTEST_ARG).spawn() else {
        return false;
    };
    let deadline = Instant::now() + SELFTEST_TIMEOUT;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.success(),
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(20));
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return false;
            }
            Err(_) => return false,
        }
    }
}

// ! No Tauri bundle format applies to a bare portable exe, so it is written beside itself and
// swapped in directly instead of going through `Update::install`. The previous exe is kept at
// its `.update-old` name as the rollback copy: there is nothing to restore it from if the signature check
// below fails, since that happens before the exe on disk is touched at all.
fn install_portable_update<R: Runtime>(
    app: &AppHandle<R>,
    exe_path: &Path,
    bytes: &[u8],
    signature: &str,
) -> Result<(), Refusal> {
    let pubkey = updater_pubkey(app).ok_or(Refusal::InstallFailed)?;
    if !verify_minisign(bytes, signature, &pubkey) {
        tracing::error!("the portable update does not match its signature");
        return Err(Refusal::SignatureRefused);
    }

    let nonce = crate::ids::random_hex(UPDATE_NONCE_BYTES);
    let temp_path = update_file(exe_path, &nonce, UPDATE_NEW);
    let backup_path = update_file(exe_path, &nonce, UPDATE_OLD);
    if let Err(error) = write_new(&temp_path, bytes) {
        tracing::warn!("the portable update could not be written: {error}");
        return Err(Refusal::InstallFailed);
    }
    if let Err(error) = replace_exe(exe_path, &backup_path, &temp_path) {
        tracing::warn!("the portable update could not be installed: {error}");
        if let Err(error) = std::fs::remove_file(&temp_path) {
            tracing::warn!("the downloaded update file could not be removed: {error}");
        }
        return Err(Refusal::InstallFailed);
    }

    // ! The swap only replaces bytes on disk: launching the result here, before the user is
    // ever asked to restart into it, is what the `.update-old` copy exists to recover from.
    if !verify_exe_starts(exe_path) {
        match rollback_failed_start(exe_path, &backup_path) {
            Err(error) => tracing::error!("the portable update rollback failed: {error}"),
            Ok(()) => tracing::warn!("the portable update failed its self-test; rolled back"),
        }
        return Err(Refusal::InstallFailed);
    }

    // ! The self-test passed, but this process still runs mapped from `backup_path` (Windows
    // lets it be renamed, not deleted, while mapped): `cleanup_stale_backup` removes it the
    // next time the new executable starts, once nothing holds it open anymore.
    Ok(())
}
