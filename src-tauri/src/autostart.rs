use super::*;

#[tauri::command]
pub(super) fn autostart_status(app: AppHandle) -> AutostartResponse {
    AutostartResponse {
        enabled: miner_kit::desktop::autostart::enabled(&app),
    }
}

#[tauri::command]
pub(super) async fn set_autostart(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    enabled: bool,
) -> Answer<()> {
    unlocked(&state).await?;

    miner_kit::desktop::autostart::set(&app, enabled).map_err(|error| {
        tracing::warn!("autostart change failed: {error}");
        ApiError::new(ErrorCode::StorageError)
    })
}
