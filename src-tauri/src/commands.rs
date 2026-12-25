use super::*;
use tauri_plugin_dialog::DialogExt;

pub(crate) type Answer<T> = Result<T, ApiError>;

// ! Strict lock: while the app password is not typed, nothing the window asks
// for reads the accounts, their history or the log, changes the system or
// installs an update.
pub(crate) async fn unlocked(state: &AppState) -> Answer<()> {
    if state.manager.vault_status().await.unlocked {
        Ok(())
    } else {
        Err(ApiError::new(ErrorCode::VaultLocked))
    }
}

#[tauri::command]
pub(super) async fn snapshot(state: tauri::State<'_, AppState>) -> Answer<SnapshotResponse> {
    Ok(SnapshotResponse {
        snapshot: state.manager.visible_snapshot().await?,
    })
}

#[tauri::command]
pub(super) async fn command(state: tauri::State<'_, AppState>, command: Command) -> Answer<()> {
    if !command.allowed_while_locked() {
        unlocked(&state).await?;
    }

    Ok(state.manager.execute(command).await?)
}

#[tauri::command]
pub(super) async fn arm_kick_login(
    state: tauri::State<'_, AppState>,
    server: tauri::State<'_, crate::kick_login::KickLoginServer>,
) -> Answer<miner_core::api::ArmKickLoginResponse> {
    unlocked(&state).await?;

    let session = state
        .manager
        .arm_kick_login(miner_core::KickLoginEntrance::Desktop)
        .await?;

    // ! Armed before the server starts, not after: a watcher tick racing the two
    // in the other order could see `armed: false` and cancel a server that only
    // hadn't been told yet. A bind failure here must still disarm, so the
    // dialog never opens kick.com toward a server that never came up.
    if let Err(err) = server.ensure_started(state.manager.clone()).await {
        state.manager.disarm_kick_login();

        return Err(err.into());
    }

    Ok(session)
}

#[tauri::command]
pub(super) async fn start_account_sign_in(
    state: tauri::State<'_, AppState>,
) -> Answer<miner_core::api::AccountSignInResponse> {
    unlocked(&state).await?;

    Ok(miner_core::api::AccountSignInResponse {
        sign_in: state.manager.start_account_sign_in().await?,
    })
}

// ! Stops the local server the same way `disarm_kick_login` (the web
// dashboard's generic command) clears the manager's session: closing the
// dialog routes here through the frontend's `disarmKickLogin`; the session
// lapsing or one account landing stop it through the watcher.
#[tauri::command]
pub(super) async fn cancel_kick_login(
    state: tauri::State<'_, AppState>,
    server: tauri::State<'_, crate::kick_login::KickLoginServer>,
) -> Answer<()> {
    state.manager.disarm_kick_login();
    server.stop().await;

    Ok(())
}

#[tauri::command]
pub(super) async fn check_pasted_token(
    state: tauri::State<'_, AppState>,
    token: String,
) -> Answer<CheckPastedTokenResponse> {
    unlocked(&state).await?;

    Ok(CheckPastedTokenResponse {
        check: state.manager.check_pasted_token(&token).await?,
    })
}

#[tauri::command]
pub(super) async fn import_tokens(
    state: tauri::State<'_, AppState>,
    tokens: Vec<String>,
    settings: AccountSettingsPatch,
    apply_existing_settings: bool,
) -> Answer<ImportTokensResponse> {
    unlocked(&state).await?;

    Ok(ImportTokensResponse {
        import: state
            .manager
            .start_import_tokens(tokens, settings, apply_existing_settings)
            .await?,
    })
}

#[tauri::command]
pub(super) async fn lookup_channel(
    state: tauri::State<'_, AppState>,
    login: String,
) -> Answer<ChannelResponse> {
    unlocked(&state).await?;

    Ok(ChannelResponse {
        channel: state.manager.lookup_channel(&login).await?,
    })
}

#[tauri::command]
pub(super) async fn search(
    state: tauri::State<'_, AppState>,
    query: String,
) -> Answer<SearchResponse> {
    unlocked(&state).await?;

    Ok(state.manager.search(&query).await?)
}

#[tauri::command]
pub(super) async fn lookup_channels(
    state: tauri::State<'_, AppState>,
    logins: Vec<String>,
) -> Answer<ChannelsLookupResponse> {
    unlocked(&state).await?;

    Ok(state.manager.lookup_channels(&logins).await?)
}

#[tauri::command]
pub(super) async fn follows(
    state: tauri::State<'_, AppState>,
    account_id: String,
) -> Answer<FollowsResponse> {
    unlocked(&state).await?;

    Ok(FollowsResponse {
        channels: state.manager.followed_channels(&account_id).await?,
    })
}

#[tauri::command]
pub(super) async fn test_notification(
    state: tauri::State<'_, AppState>,
    request: NotificationTestRequest,
) -> Answer<NotificationTest> {
    unlocked(&state).await?;

    Ok(state.manager.test_notification_target(request).await?)
}

#[tauri::command]
pub(super) async fn preview_notifications(
    state: tauri::State<'_, AppState>,
    request: NotificationPreviewRequest,
) -> Answer<NotificationPreviewResponse> {
    unlocked(&state).await?;

    Ok(NotificationPreviewResponse {
        previews: state.manager.preview_notifications(&request),
    })
}

#[tauri::command]
pub(super) async fn test_proxy(
    state: tauri::State<'_, AppState>,
    url: String,
    target: ProxyTestTarget,
) -> Answer<ProxyTestResponse> {
    unlocked(&state).await?;

    Ok(state.manager.test_proxy(&url, target).await?)
}

#[tauri::command]
pub(super) async fn predictions_export(
    state: tauri::State<'_, AppState>,
    query: PredictionExportQuery,
) -> Answer<PredictionExportResponse> {
    unlocked(&state).await?;

    Ok(state.manager.predictions_export(&query).await?)
}

#[tauri::command]
pub(super) async fn history(
    state: tauri::State<'_, AppState>,
    query: HistoryQuery,
) -> Answer<HistoryResponse> {
    unlocked(&state).await?;

    Ok(state.manager.history_page(&query).await?)
}

#[tauri::command]
pub(super) async fn history_predictions(
    state: tauri::State<'_, AppState>,
    query: HistoryPredictionsQuery,
) -> Answer<JournalPredictionsPage> {
    unlocked(&state).await?;

    Ok(state.manager.history_predictions(&query).await?)
}

#[tauri::command]
pub(super) async fn view_state(
    state: tauri::State<'_, AppState>,
) -> Answer<miner_kit::view_state::ViewState> {
    unlocked(&state).await?;

    Ok(state.manager.view_state()?)
}

#[tauri::command]
pub(super) async fn update_view_state(
    state: tauri::State<'_, AppState>,
    update: miner_kit::view_state::ViewStateUpdate,
) -> Answer<()> {
    unlocked(&state).await?;

    Ok(state.manager.update_view_state(update)?)
}

#[tauri::command]
pub(super) async fn history_stats(
    state: tauri::State<'_, AppState>,
    query: HistoryStatsQuery,
) -> Answer<HistoryStatsResponse> {
    unlocked(&state).await?;

    Ok(state.manager.history_stats(&query).await?)
}

#[tauri::command]
pub(super) async fn history_curve(
    state: tauri::State<'_, AppState>,
    query: HistoryCurveQuery,
) -> Answer<HistoryCurveResponse> {
    unlocked(&state).await?;

    Ok(state.manager.history_curve(&query).await?)
}

#[tauri::command]
pub(super) async fn catalog(state: tauri::State<'_, AppState>) -> Answer<CatalogResponse> {
    unlocked(&state).await?;

    Ok(state.manager.catalog_list().await)
}

#[tauri::command]
pub(super) async fn local_api_tokens(
    state: tauri::State<'_, AppState>,
) -> Answer<miner_core::api::LocalApiTokensResponse> {
    unlocked(&state).await?;

    Ok(miner_core::api::LocalApiTokensResponse {
        tokens: state.manager.local_api_tokens()?,
    })
}

#[tauri::command]
pub(super) async fn create_local_api_token(
    state: tauri::State<'_, AppState>,
    request: CreateLocalApiTokenRequest,
) -> Answer<CreateLocalApiTokenResponse> {
    unlocked(&state).await?;

    Ok(state.manager.create_local_api_token(request)?)
}

#[tauri::command]
pub(super) async fn revoke_local_api_token(
    state: tauri::State<'_, AppState>,
    id: String,
) -> Answer<()> {
    unlocked(&state).await?;

    state.manager.revoke_local_api_token(&id)?;

    Ok(())
}

#[tauri::command]
pub(super) async fn local_api_webhooks(
    state: tauri::State<'_, AppState>,
) -> Answer<WebhooksResponse> {
    unlocked(&state).await?;

    Ok(WebhooksResponse {
        webhooks: state.manager.local_api_webhooks()?,
    })
}

#[tauri::command]
pub(super) async fn create_webhook(
    state: tauri::State<'_, AppState>,
    request: CreateWebhookRequest,
) -> Answer<CreateWebhookResponse> {
    unlocked(&state).await?;

    Ok(state.manager.create_webhook(request)?)
}

#[tauri::command]
pub(super) async fn update_webhook(
    state: tauri::State<'_, AppState>,
    request: UpdateWebhookRequest,
) -> Answer<()> {
    unlocked(&state).await?;

    Ok(state.manager.update_webhook(request)?)
}

#[tauri::command]
pub(super) async fn delete_webhook(state: tauri::State<'_, AppState>, id: String) -> Answer<()> {
    unlocked(&state).await?;

    Ok(state.manager.delete_webhook(&id)?)
}

#[tauri::command]
pub(super) async fn regenerate_webhook_secret(
    state: tauri::State<'_, AppState>,
    id: String,
) -> Answer<RegenerateWebhookSecretResponse> {
    unlocked(&state).await?;

    Ok(state.manager.regenerate_webhook_secret(&id)?)
}

#[tauri::command]
pub(super) async fn test_webhook(
    state: tauri::State<'_, AppState>,
    id: String,
) -> Answer<miner_core::api::WebhookDelivery> {
    unlocked(&state).await?;

    state
        .webhooks
        .test(&id)
        .await
        .ok_or_else(|| ApiError::new(ErrorCode::NotFound))
}

#[tauri::command]
pub(super) async fn webhook_deliveries(
    state: tauri::State<'_, AppState>,
    id: String,
) -> Answer<miner_core::api::WebhookDeliveriesResponse> {
    unlocked(&state).await?;

    Ok(miner_core::api::WebhookDeliveriesResponse {
        deliveries: state.webhooks.log.deliveries(&id),
    })
}

#[tauri::command]
pub(super) async fn remote_access_status(
    state: tauri::State<'_, AppState>,
) -> Answer<miner_core::api::RemoteAccessStatus> {
    unlocked(&state).await?;

    Ok(state.remote_access.status())
}

#[tauri::command]
pub(super) async fn remote_access_start(
    state: tauri::State<'_, AppState>,
    method: miner_core::api::RemoteAccessMethod,
    password: String,
) -> Answer<miner_core::api::RemoteAccessStatus> {
    unlocked(&state).await?;

    Ok(state.remote_access.start(method, password).await)
}

#[tauri::command]
pub(super) async fn remote_access_stop(
    state: tauri::State<'_, AppState>,
) -> Answer<miner_core::api::RemoteAccessStatus> {
    unlocked(&state).await?;
    state.remote_access.stop().await;

    Ok(state.remote_access.status())
}

#[tauri::command]
pub(super) async fn local_api_server_status(
    state: tauri::State<'_, AppState>,
) -> Answer<LocalApiServerStatus> {
    unlocked(&state).await?;

    Ok(state.local_api_server.status())
}

// ! Saved only once the port listens: a port another program holds is
// refused and changes nothing.
#[tauri::command]
pub(super) async fn local_api_server_start(
    state: tauri::State<'_, AppState>,
    port: u16,
    reach: LocalApiReach,
) -> Answer<LocalApiServerStatus> {
    unlocked(&state).await?;

    let status = state.local_api_server.start(port, reach).await;

    if status.running {
        state
            .manager
            .set_local_api(LocalApiSettings {
                enabled: true,
                port,
                reach,
            })
            .await?;
    }

    Ok(status)
}

#[tauri::command]
pub(super) async fn local_api_server_stop(
    state: tauri::State<'_, AppState>,
) -> Answer<LocalApiServerStatus> {
    unlocked(&state).await?;
    state.local_api_server.stop().await;
    state.manager.set_local_api_enabled(false).await?;

    Ok(state.local_api_server.status())
}

#[tauri::command]
pub(super) async fn logs(
    state: tauri::State<'_, AppState>,
    query: LogsQuery,
) -> Answer<LogsResponse> {
    unlocked(&state).await?;

    Ok(state.manager.logs_page(&query))
}

#[tauri::command]
pub(super) async fn requests(
    state: tauri::State<'_, AppState>,
    query: RequestsQuery,
) -> Answer<RequestsResponse> {
    unlocked(&state).await?;

    Ok(state.manager.requests_page(query).await?)
}

#[tauri::command]
pub(super) fn set_window_shown(app: AppHandle, shown: bool) {
    window_shown(&app, shown);
}

// ! The window listens from now on: the next push is the whole snapshot.
#[tauri::command]
pub(super) fn resend_snapshot(asked: tauri::State<'_, SnapshotAsked>) {
    asked.0.notify_one();
}

#[tauri::command]
pub(super) async fn close_window(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    action: CloseAction,
) -> Answer<()> {
    let action = if action == CloseAction::Tray {
        CloseAction::Tray
    } else {
        CloseAction::Quit
    };

    let mut settings = state.manager.global_settings().await;
    settings.close_action = action;
    state.manager.set_global_settings(settings).await?;

    if action == CloseAction::Tray {
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.hide();
            window_shown(&app, false);
        }
    } else {
        miner_kit::desktop::quit::<AppState, _>(app).await;
    }

    Ok(())
}

#[tauri::command]
pub(super) fn app_info(folder: tauri::State<'_, DataFolder>) -> AppInfoResponse {
    AppInfoResponse {
        app: AppInfo::new(&folder.path, &logs_dir(&folder.path)),
    }
}

#[tauri::command]
pub(super) fn startup_problem(folder: tauri::State<'_, DataFolder>) -> StartupProblemResponse {
    StartupProblemResponse {
        problem: folder.problem.as_ref().map(|error| StartupProblem {
            code: error.code(),
            detail: miner_core::logs::redact(&error.to_string()).into_owned(),
            data_dir: folder.path.to_string_lossy().into_owned(),
            version: miner_core::VERSION.to_owned(),
        }),
    }
}

#[tauri::command]
pub(super) async fn quit(app: AppHandle) {
    miner_kit::desktop::quit::<AppState, _>(app).await;
}

fn open_directory(app: &AppHandle, dir: &Path) -> Answer<()> {
    tauri_plugin_opener::OpenerExt::opener(app)
        .open_path(dir.to_string_lossy().to_string(), None::<&str>)
        .map_err(|error| {
            tracing::warn!("opening a folder failed: {error}");
            ApiError::new(ErrorCode::StorageError)
        })
}

#[tauri::command]
pub(super) async fn open_logs_directory(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    folder: tauri::State<'_, DataFolder>,
) -> Answer<()> {
    unlocked(&state).await?;

    open_directory(&app, &logs_dir(&folder.path))
}

#[tauri::command]
pub(super) fn open_data_directory(
    app: AppHandle,
    folder: tauri::State<'_, DataFolder>,
) -> Answer<()> {
    open_directory(&app, &folder.path)
}

// ! Which of the Journal's two views an export holds: the window builds the file from what it
// shows, the app only saves it. Hand-mirrored as `JournalExportView` in the kit's
// `journal.constants.ts`.
#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(super) enum JournalExportView {
    Events,
    Technical,
}

// ! Opens the dialog and writes the file itself, from the query: the webview
// never names a path or the content, so it needs no `dialog:allow-save`
// capability. `None` means the user closed the dialog. The content is written
// as-is (a CSV already carries its UTF-8 BOM). Off the async workers: the
// dialog stays open as long as the user leaves it, and the accounts keep
// running meanwhile.
async fn save_export(
    app: AppHandle,
    name: &'static str,
    extension: &'static str,
    content: String,
) -> Answer<Option<String>> {
    tokio::task::spawn_blocking(move || save_export_blocking(&app, name, extension, &content))
        .await
        .map_err(|error| {
            tracing::warn!("the export dialog stopped: {error}");
            ApiError::new(ErrorCode::StorageError)
        })?
}

fn save_export_blocking(
    app: &AppHandle,
    name: &str,
    extension: &str,
    content: &str,
) -> Answer<Option<String>> {
    let filename = format!(
        "{name}-{}.{extension}",
        jiff::Timestamp::now().strftime("%Y-%m-%d")
    );
    let Some(path) = app
        .dialog()
        .file()
        .set_file_name(&filename)
        .add_filter(extension.to_uppercase(), &[extension])
        .blocking_save_file()
    else {
        return Ok(None);
    };

    let path = path.into_path().map_err(|error| {
        tracing::warn!("resolving the export path failed: {error}");
        ApiError::new(ErrorCode::StorageError)
    })?;

    std::fs::write(&path, content).map_err(|error| {
        tracing::warn!("writing the export failed: {error}");
        ApiError::new(ErrorCode::StorageError)
    })?;

    Ok(Some(path.to_string_lossy().into_owned()))
}

#[tauri::command]
pub(super) async fn save_journal_file(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    view: JournalExportView,
    format: miner_kit::predictions::history::ExportFormat,
    content: String,
) -> Answer<Option<String>> {
    unlocked(&state).await?;

    let name = match view {
        JournalExportView::Events => "journal",
        JournalExportView::Technical => "technical-logs",
    };

    save_export(app, name, format.extension(), content).await
}

// ! The accounts' settings file the dashboard built (`settingsFile` in the kit's
// `ui/src/lib/accounts/settings-file.ts`): the app only saves it where the user picks.
#[tauri::command]
pub(super) async fn save_account_settings_file(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    content: String,
) -> Answer<Option<String>> {
    unlocked(&state).await?;

    save_export(app, "account-settings", "json", content).await
}

// ! No `ts-rs` binding: hand-mirrored as `ExportPredictionsResultType` in `ui/src/lib/api/tauri.ts`.
#[derive(serde::Serialize)]
pub(super) struct ExportPredictionsResult {
    path: String,
    predictions: u32,
    truncated: bool,
}

#[tauri::command]
pub(super) async fn export_predictions_file(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    query: PredictionExportQuery,
) -> Answer<Option<ExportPredictionsResult>> {
    unlocked(&state).await?;

    let response = state.manager.predictions_export(&query).await?;

    Ok(save_export(
        app,
        "predictions",
        query.format.extension(),
        response.content,
    )
    .await?
    .map(|path| ExportPredictionsResult {
        path,
        predictions: response.predictions,
        truncated: response.truncated,
    }))
}
