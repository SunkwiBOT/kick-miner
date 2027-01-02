use std::sync::Arc;

use miner_core::api::AvailableUpdate;
use miner_core::error::{ApiError, ErrorCode};
use miner_core::notifications::{desktop_wanted, notice, DesktopNotifier};
use miner_core::requests::{RequestKind, RequestLog};
use miner_core::Manager;
use miner_kit::desktop::updates::{
    self, FailedUpdateDto, FoundUpdate, PendingUpdate, Refusal, UpdaterApp,
};
use miner_kit::updates::UpdateAnnouncement;
use tauri::{AppHandle, State};

use crate::AppState;

type Answer<T> = Result<T, ApiError>;

impl UpdaterApp for AppState {
    type Kind = RequestKind;
    type Error = ApiError;

    const REPOSITORY_URL: &'static str = miner_core::REPOSITORY_URL;
    const SPARE_PUBKEY: &'static str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDFFOTM0NDc3RTQ2MUI5OTYKUldTV3VXSGtkMFNUSG9uTHo2aThPN0p3ZGd5V09McXNUS2F2OWhYdHlkcldXRVFnQkVjTzNkdTIK";
    const CHECK: RequestKind = RequestKind::UpdateCheck;
    const DOWNLOAD: RequestKind = RequestKind::UpdateDownload;

    fn refused(refusal: Refusal) -> ApiError {
        ApiError::new(match refusal {
            Refusal::NotSupported => ErrorCode::NotSupported,
            Refusal::NotFound => ErrorCode::NotFound,
            Refusal::Network => ErrorCode::NetworkError,
            Refusal::SignatureRefused => ErrorCode::UpdateSignatureRefused,
            Refusal::InstallFailed => ErrorCode::UpdateInstallFailed,
        })
    }

    async fn unlocked(&self) -> Answer<()> {
        crate::unlocked(self).await
    }

    fn requests(&self) -> &RequestLog {
        &self.manager.requests
    }

    fn update_checked(&self) {
        self.manager.update_checked();
    }

    fn clear_update(&self) {
        self.manager.clear_update();
    }

    fn announce_update(&self, update: &AvailableUpdate) -> UpdateAnnouncement {
        self.manager
            .announce_update(update)
            .inspect_err(|error| tracing::warn!(%error, "the new version was not announced"))
            .unwrap_or(UpdateAnnouncement::Known)
    }

    fn take_failed_update(&self) -> Option<String> {
        self.manager
            .take_failed_update()
            .inspect_err(|error| tracing::warn!(%error, "the failed update was not read"))
            .ok()
            .flatten()
    }

    fn note_failed_update(&self, version: &str) {
        if let Err(error) = self.manager.note_failed_update(version) {
            tracing::warn!(%error, "the failed update was not noted");
        }
    }
}

#[tauri::command]
pub async fn check_for_update(app: AppHandle) -> Answer<Option<AvailableUpdate>> {
    updates::check_for_update::<AppState, _>(&app).await
}

#[tauri::command]
pub fn found_update(found: State<'_, FoundUpdate>) -> Option<AvailableUpdate> {
    updates::found_update(&found)
}

#[tauri::command]
pub fn take_failed_update(app: AppHandle) -> Option<FailedUpdateDto> {
    updates::take_failed_update::<AppState, _>(&app)
}

#[tauri::command]
pub async fn download_update(
    app: AppHandle,
    found: State<'_, FoundUpdate>,
    pending: State<'_, PendingUpdate>,
) -> Answer<AvailableUpdate> {
    updates::download_update::<AppState, _>(&app, &found, &pending).await
}

#[tauri::command]
pub async fn apply_update(
    app: AppHandle,
    pending: State<'_, PendingUpdate>,
    version: String,
) -> Answer<()> {
    updates::apply_update::<AppState, _>(&app, &pending, version).await
}

pub async fn check_regularly(app: AppHandle, manager: Arc<Manager>, desktop: DesktopNotifier) {
    updates::check_regularly::<AppState, _, _>(app, &*manager, |info| {
        remind(&manager, &desktop, info)
    })
    .await;
}

async fn remind(manager: &Manager, desktop: &DesktopNotifier, info: AvailableUpdate) {
    let settings = manager.global_settings().await;

    let event = Manager::update_event(&info.version);

    if desktop_wanted(&settings.notifications, &event) {
        desktop.notify(notice(event, &settings));
    }
}
