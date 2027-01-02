mod assets;
mod auth;
mod failure;
mod local_api;
mod push;

use std::future::Future;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::{DefaultBodyLimit, Request, State};
use axum::http::{header, HeaderMap, HeaderName, HeaderValue, Method, StatusCode, Uri};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use miner_core::api::LocalApiPermission;
use miner_core::api::{
    AccountSignInResponse, AccountsFileOpening, ApiRoute, AppInfo, AppInfoResponse, AuthResponse,
    AuthStatus, BetsExport, BetsExportQuery, CatalogResponse, ChannelQuery, ChannelResponse,
    ChannelsLookupRequest, ChannelsLookupResponse, CheckPastedTokenRequest,
    CheckPastedTokenResponse, Command, CreateLocalApiTokenRequest, CreateLocalApiTokenResponse,
    CreateWebhookRequest, CreateWebhookResponse, ExportAccountsRequest, ExportAccountsResponse,
    FollowsQuery, FollowsResponse, HistoryCurveQuery, HistoryCurveResponse, HistoryExportQuery,
    HistoryExportResponse, HistoryPredictionsQuery, HistoryQuery, HistoryResponse,
    HistoryStatsQuery, HistoryStatsResponse, ImportAccountsRequest, ImportTokensRequest,
    ImportTokensResponse, JournalPredictionsPage, LocalApiSwitchRequest, LocalApiTokenIdRequest,
    LocalApiTokensResponse, LogFileQuery, LogFilesResponse, LogsQuery, LogsResponse,
    NotificationPreview, NotificationPreviewRequest, NotificationPreviewResponse, NotificationTest,
    NotificationTestRequest, OpenAccountsFileRequest, PredictionExportQuery,
    PredictionExportResponse, ProxyTestRequest, ProxyTestResponse, RegenerateWebhookSecretResponse,
    RequestsQuery, RequestsResponse, SearchQuery, SearchResponse, ServerMessage, SettingsCaller,
    SnapshotResponse, StrategyHistory, StrategyHistoryQuery, SummaryPreviewRequest,
    SummaryTestRequest, UpdateCheck, UpdateCheckResponse, UpdateWebhookRequest,
    WebhookDeliveriesResponse, WebhookDelivery, WebhookIdRequest, WebhooksResponse,
};
use miner_core::error::{ApiError, ErrorCode};
use miner_core::Manager;
use miner_kit::local_api::{Permission, Permissions};
use tower_http::set_header::SetResponseHeaderLayer;

use crate::feed::SnapshotFeed;
use crate::local_api::{command_permission, route_callers, Webhooks};
use miner_core::updates::Releases;
use miner_kit::server::access::{Access, SECURE_WEBSOCKET_SCHEME};
use miner_kit::server::attempts::SignInAttempts;
use miner_kit::server::framing::FrameAncestors;
use miner_kit::server::gate::{self, Body, ClientAddress, Grant, Params, API_CACHE_CONTROL};
use miner_kit::server::sessions::{SessionLease, Sessions};
use miner_kit::view_state::{ViewState, ViewStateUpdate};

pub use crate::assets::ui_build;
use assets::*;
use auth::*;
use failure::*;
use local_api::*;
use push::*;

const BODY_LIMIT_BYTES: usize = 256 * 1024;
// ! The file travels as a JSON string, each of its own quotes escaped, beside the settings made of it.
const ACCOUNTS_FILE_BODY_LIMIT_BYTES: usize = 3 * miner_kit::accounts_file::MAX_BYTES;
// ! The desktop window's policy (`tauri.conf.json`) without its `ipc:` sources, plus the push channel's websocket and the framing rule a window never needs: the two change together.
// The same origin may always frame the dashboard: Home Assistant's ingress shows it in an iframe of its own page, served from that origin.
const CONTENT_SECURITY_POLICY: &str = "default-src 'self'; img-src 'self' data: https://files.kick.com https://ext.cdn.kick.com https://content.kick.com https://kick.com/img/; style-src 'self' 'unsafe-inline'; font-src 'self'; connect-src 'self' {connect}; object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors {frame_ancestors}";
const STRICT_TRANSPORT_SECURITY: &str = "max-age=31536000";
const PERMISSIONS_POLICY: &str = "camera=(), microphone=(), geolocation=(), payment=(), usb=()";
const PERMISSIONS_POLICY_HEADER: HeaderName = HeaderName::from_static("permissions-policy");

pub struct AppState {
    pub manager: Arc<Manager>,
    pub snapshots: Arc<SnapshotFeed>,
    pub access: Access,
    pub sessions: Sessions,
    pub attempts: SignInAttempts,
    pub token_attempts: SignInAttempts,
    pub webhooks: Arc<Webhooks>,
    pub releases: Releases,
    pub frame_ancestors: FrameAncestors,
    // ! Per install (`cookie_name`): two miners sharing one host never
    // clash on the dashboard's cookie, whatever its name.
    pub cookie_name: String,
    // ! The folders of the machine the miner runs on, which the dashboard shows but never opens.
    pub info: AppInfo,
    // ! The desktop app's local API port: local API tokens only (`Gate::tokens_only`).
    pub tokens_only: bool,
}

impl AppState {
    // ! Runs for the server's whole life: ends each cookie session left idle
    // past the auto-lock setting, read again whenever the settings change.
    pub async fn end_idle_sessions(&self) {
        let manager = &self.manager;

        self.sessions
            .end_idle(&manager.changed, move || async move {
                manager.global_settings().await.auto_lock.idle_limit()
            })
            .await;
    }

    // ! Runs for the server's whole life: a token revoked anywhere ends its
    // open streams here at once. Subscribed on the call, not on the first
    // poll, so no revocation slips in before the task first runs.
    pub fn end_revoked_token_sessions(self: &Arc<Self>) -> impl Future<Output = ()> + 'static {
        let revocations = self.manager.subscribe_token_revocations();
        let state = self.clone();

        async move { state.sessions.watch_token_revocations(revocations).await }
    }
}

pub type Shared = Arc<AppState>;

const COOKIE_APP: &str = "km";

pub fn session_cookie_name(install_id: &str, public: bool) -> String {
    miner_kit::server::sessions::cookie_name(COOKIE_APP, install_id, public)
}

// ! A local dashboard has no fixed address: its websocket is the one of the address the page was opened at.
fn content_security_policy(
    access: &Access,
    frame_ancestors: &FrameAncestors,
    host: Option<&str>,
) -> HeaderValue {
    let connect = match access {
        Access::Local { .. } => host
            .filter(|host| {
                !host.is_empty()
                    && host
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b".-:[]".contains(&b))
            })
            .map(|host| format!("ws://{host} wss://{host}"))
            .unwrap_or_default(),
        Access::Public { url, .. } => {
            let mut websocket = url.clone();
            let _ = websocket.set_scheme(SECURE_WEBSOCKET_SCHEME);

            websocket.origin().ascii_serialization()
        }
    };

    let policy = CONTENT_SECURITY_POLICY
        .replace("{connect}", &connect)
        .replace("{frame_ancestors}", &frame_ancestors.sources());

    HeaderValue::from_str(&policy)
        .expect("the public address, a checked host and parsed origins are valid header values")
}

async fn security_policy(State(state): State<Shared>, request: Request, next: Next) -> Response {
    let host = request
        .headers()
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let mut response = next.run(request).await;

    response.headers_mut().insert(
        header::CONTENT_SECURITY_POLICY,
        content_security_policy(&state.access, &state.frame_ancestors, host.as_deref()),
    );

    response
}

pub fn router(state: Shared) -> Router {
    let public = state.access.is_public();
    let framed_elsewhere = !state.frame_ancestors.is_empty();
    let tokens_only = state.tokens_only;
    let protected = Router::new()
        .route(ApiRoute::Activity.path(), post(gate::activity))
        .route(
            ApiRoute::ChangePassword.path(),
            post(gate::change_password::<AppState>),
        )
        .route(ApiRoute::App.path(), get(app_info))
        .route(ApiRoute::Snapshot.path(), get(snapshot))
        .route(ApiRoute::Command.path(), post(command))
        .route(ApiRoute::Catalog.path(), get(catalog))
        .route(ApiRoute::UpdatesCheck.path(), post(check_for_update))
        .route(ApiRoute::CheckPastedToken.path(), post(check_pasted_token))
        .route(ApiRoute::ImportTokens.path(), post(import_tokens))
        .merge(accounts_file_routes())
        .route(ApiRoute::AccountSignIn.path(), post(start_account_sign_in))
        .route(ApiRoute::Channel.path(), get(lookup_channel))
        .route(ApiRoute::ChannelsLookup.path(), post(lookup_channels))
        .route(ApiRoute::Search.path(), get(search))
        .route(ApiRoute::Follows.path(), get(follows))
        .route(ApiRoute::NotificationsTest.path(), post(test_notification))
        .route(
            ApiRoute::NotificationsPreview.path(),
            post(preview_notifications),
        )
        .route(
            ApiRoute::NotificationsSummaryPreview.path(),
            post(preview_summary),
        )
        .route(
            ApiRoute::NotificationsSummaryTest.path(),
            post(test_summary),
        )
        .route(ApiRoute::ProxyTest.path(), post(test_proxy))
        .route(ApiRoute::History.path(), get(history))
        .route(ApiRoute::HistoryExport.path(), get(history_export))
        .route(
            ApiRoute::HistoryPredictions.path(),
            get(history_predictions),
        )
        .route(ApiRoute::PredictionsExport.path(), get(predictions_export))
        .route(ApiRoute::Bets.path(), get(strategy_history))
        .route(ApiRoute::BetsExport.path(), get(bets_export))
        .route(ApiRoute::ViewState.path(), get(view_state))
        .route(ApiRoute::ViewStateUpdate.path(), post(update_view_state))
        .route(ApiRoute::HistoryStats.path(), get(history_stats))
        .route(ApiRoute::HistoryCurve.path(), get(history_curve))
        .route(ApiRoute::Logs.path(), get(logs))
        .route(ApiRoute::LogFiles.path(), get(log_files))
        .route(ApiRoute::LogFile.path(), get(log_file))
        .route(ApiRoute::Requests.path(), get(requests))
        .route(ApiRoute::Events.path(), get(events))
        .route(ApiRoute::LocalApiSwitch.path(), post(switch_local_api))
        .route(
            ApiRoute::LocalApiTokens.path(),
            get(list_local_api_tokens).post(create_local_api_token),
        )
        .route(
            ApiRoute::LocalApiTokenRevoke.path(),
            post(revoke_local_api_token),
        )
        .route(
            ApiRoute::LocalApiTokenRevokeSelf.path(),
            post(revoke_own_local_api_token),
        )
        .route(
            ApiRoute::LocalApiWebhooks.path(),
            get(list_webhooks).post(create_webhook),
        )
        .route(ApiRoute::LocalApiWebhookUpdate.path(), post(update_webhook))
        .route(ApiRoute::LocalApiWebhookDelete.path(), post(delete_webhook))
        .route(
            ApiRoute::LocalApiWebhookRegenerateSecret.path(),
            post(regenerate_webhook_secret),
        )
        .route(ApiRoute::LocalApiWebhookTest.path(), post(test_webhook))
        .route(
            ApiRoute::LocalApiWebhookDeliveries.path(),
            get(webhook_deliveries),
        )
        .route(ApiRoute::LocalApiEvents.path(), get(local_api_events))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            gate::require_session::<AppState>,
        ));

    let router = Router::new()
        .route(
            ApiRoute::Auth.path(),
            get(auth_status)
                .post(gate::login::<AppState>)
                .delete(gate::logout::<AppState>),
        )
        .route(
            ApiRoute::ChoosePassword.path(),
            post(gate::choose_password::<AppState>),
        )
        .merge(protected)
        // ! Inside the admission check; a route's own layers do not wrap its fallback.
        .method_not_allowed_fallback(gate::method_not_allowed::<AppState>)
        .route_layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static(API_CACHE_CONTROL),
        ))
        // ! The desktop's local API port serves no page: nothing there signs in through one.
        .fallback(move |method: Method, uri: Uri| async move {
            if tokens_only || !matches!(method, Method::GET | Method::HEAD) {
                Failure::from(ErrorCode::NotFound).into_response()
            } else {
                static_file(uri).await
            }
        })
        .layer(middleware::from_fn_with_state(
            state.clone(),
            gate::admit::<AppState>,
        ))
        // ! Added after the admission check, which only wraps the routes above:
        // Docker's health check calls it over plain HTTP from inside the container.
        .route(
            ApiRoute::Health.path(),
            get(|| async { StatusCode::NO_CONTENT }).fallback(gate::method_not_allowed::<AppState>),
        )
        .layer(DefaultBodyLimit::max(BODY_LIMIT_BYTES))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::REFERRER_POLICY,
            HeaderValue::from_static("no-referrer"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            HeaderName::from_static("x-robots-tag"),
            HeaderValue::from_static("noindex, nofollow"),
        ))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            security_policy,
        ))
        .layer(SetResponseHeaderLayer::overriding(
            PERMISSIONS_POLICY_HEADER,
            HeaderValue::from_static(PERMISSIONS_POLICY),
        ))
        .layer(tower_http::compression::CompressionLayer::new())
        .with_state(state);

    let router = if framed_elsewhere {
        router
    } else {
        router.layer(SetResponseHeaderLayer::overriding(
            header::X_FRAME_OPTIONS,
            HeaderValue::from_static("SAMEORIGIN"),
        ))
    };

    if public {
        return router.layer(SetResponseHeaderLayer::overriding(
            header::STRICT_TRANSPORT_SECURITY,
            HeaderValue::from_static(STRICT_TRANSPORT_SECURITY),
        ));
    }

    router
}

// ! Read only once the session is checked, like any body.
fn accounts_file_routes() -> Router<Shared> {
    Router::new()
        .route(ApiRoute::AccountsFileExport.path(), post(export_accounts))
        .route(ApiRoute::AccountsFileOpen.path(), post(open_accounts_file))
        .route(ApiRoute::AccountsFileImport.path(), post(import_accounts))
        .layer(DefaultBodyLimit::max(ACCOUNTS_FILE_BODY_LIMIT_BYTES))
}

async fn snapshot(
    State(state): State<Shared>,
    Extension(Grant(granted)): Extension<Grant>,
) -> Result<Json<SnapshotResponse>, Failure> {
    let mut snapshot = state.manager.visible_snapshot().await?;

    snapshot.build = ui_build();
    local_api::Shown::to(&granted).hide(&mut snapshot);

    Ok(Json(SnapshotResponse { snapshot }))
}

async fn command(
    State(state): State<Shared>,
    Extension(Grant(granted)): Extension<Grant>,
    Body(command): Body<Command>,
) -> Result<StatusCode, Failure> {
    require(granted, command_permission(&command))?;

    if command.manages_vault() {
        return Err(miner_core::Error::NotSupported.into());
    }

    if !command.allowed_while_locked() {
        unlocked(&state).await?;
    }

    // ! Checked by the manager under the lock of the save itself (see
    // `set_global_settings_as`, `set_account_settings_as`).
    let caller = SettingsCaller {
        admin: granted.allows(Permission::Admin),
        sees_secrets: granted.allows(Permission::SettingsWrite),
        spends_points: granted.allows(Permission::PointsWrite),
        claims_drops: granted.allows(Permission::DropsWrite),
    };

    match command {
        Command::SetGlobalSettings { settings } => {
            state
                .manager
                .set_global_settings_as(settings, caller)
                .await?
        }
        Command::SetAccountSettings {
            account_id,
            settings,
        } => {
            state
                .manager
                .set_account_settings_as(&account_id, settings, caller)
                .await?
        }
        command => state.manager.execute(command).await?,
    }

    Ok(StatusCode::NO_CONTENT)
}

fn require(granted: Permissions, permission: Permission) -> Result<(), Failure> {
    if granted.allows(permission) {
        Ok(())
    } else {
        Err(miner_core::Error::MissingPermission(permission.to_string()).into())
    }
}

async fn check_pasted_token(
    State(state): State<Shared>,
    Body(request): Body<CheckPastedTokenRequest>,
) -> Result<Json<CheckPastedTokenResponse>, Failure> {
    Ok(Json(CheckPastedTokenResponse {
        check: state.manager.check_pasted_token(&request.token).await?,
    }))
}

async fn import_tokens(
    State(state): State<Shared>,
    Extension(Grant(granted)): Extension<Grant>,
    Body(request): Body<ImportTokensRequest>,
) -> Result<(StatusCode, Json<ImportTokensResponse>), Failure> {
    // ! A proxy is a destination: only an admin picks
    // one for the accounts this batch creates, or overwrites the existing ones'.
    if !request.settings.proxy.is_empty() || request.apply_existing_settings {
        require(granted, Permission::Admin)?;
    }

    // ! Accepted: each line is checked in the background, followed in the snapshot.
    Ok((
        StatusCode::ACCEPTED,
        Json(ImportTokensResponse {
            import: state
                .manager
                .start_import_tokens(
                    request.tokens,
                    request.settings,
                    request.apply_existing_settings,
                )
                .await?,
        }),
    ))
}

async fn start_account_sign_in(
    State(state): State<Shared>,
) -> Result<Json<AccountSignInResponse>, Failure> {
    Ok(Json(AccountSignInResponse {
        sign_in: state.manager.start_account_sign_in().await?,
    }))
}

// ! What signs the accounts in leaves here in the answer alone: asked with the password again, and
// never by a local API token (`Callers::App`).
async fn export_accounts(
    State(state): State<Shared>,
    Extension(client): Extension<ClientAddress>,
    Extension(lease): Extension<SessionLease>,
    Body(request): Body<ExportAccountsRequest>,
) -> Result<Json<ExportAccountsResponse>, Response> {
    gate::confirm_password(&*state, client, &lease, request.current_password.as_deref()).await?;

    let content = state
        .manager
        .export_accounts(request)
        .await
        .map_err(|error| Failure::from(error).into_response())?;

    Ok(Json(ExportAccountsResponse { content }))
}

async fn open_accounts_file(
    State(state): State<Shared>,
    Body(request): Body<OpenAccountsFileRequest>,
) -> Result<Json<AccountsFileOpening>, Failure> {
    Ok(Json(
        state
            .manager
            .open_accounts_file(request.content, request.password)
            .await?,
    ))
}

// ! Accepted: each account is checked in the background, followed in the snapshot.
async fn import_accounts(
    State(state): State<Shared>,
    Body(request): Body<ImportAccountsRequest>,
) -> Result<(StatusCode, Json<ImportTokensResponse>), Failure> {
    Ok((
        StatusCode::ACCEPTED,
        Json(ImportTokensResponse {
            import: state.manager.import_accounts(request).await?,
        }),
    ))
}

async fn lookup_channel(
    State(state): State<Shared>,
    Params(query): Params<ChannelQuery>,
) -> Result<Json<ChannelResponse>, Failure> {
    Ok(Json(ChannelResponse {
        channel: state.manager.lookup_channel(&query.login).await?,
    }))
}

async fn search(
    State(state): State<Shared>,
    Params(query): Params<SearchQuery>,
) -> Result<Json<SearchResponse>, Failure> {
    Ok(Json(state.manager.search(&query.query).await?))
}

async fn lookup_channels(
    State(state): State<Shared>,
    Body(request): Body<ChannelsLookupRequest>,
) -> Result<Json<ChannelsLookupResponse>, Failure> {
    Ok(Json(state.manager.lookup_channels(&request.logins).await?))
}

async fn follows(
    State(state): State<Shared>,
    Params(query): Params<FollowsQuery>,
) -> Result<Json<FollowsResponse>, Failure> {
    Ok(Json(FollowsResponse {
        channels: state.manager.followed_channels(&query.account_id).await?,
    }))
}

async fn test_notification(
    State(state): State<Shared>,
    Body(request): Body<NotificationTestRequest>,
) -> Result<Json<NotificationTest>, Failure> {
    Ok(Json(state.manager.test_notification_target(request).await?))
}

async fn preview_notifications(
    State(state): State<Shared>,
    Body(request): Body<NotificationPreviewRequest>,
) -> Json<NotificationPreviewResponse> {
    Json(NotificationPreviewResponse {
        previews: state.manager.preview_notifications(&request),
    })
}

async fn preview_summary(
    State(state): State<Shared>,
    Body(request): Body<SummaryPreviewRequest>,
) -> Result<Json<NotificationPreview>, Failure> {
    Ok(Json(state.manager.preview_summary(&request).await?))
}

async fn test_summary(
    State(state): State<Shared>,
    Body(request): Body<SummaryTestRequest>,
) -> Result<Json<NotificationTest>, Failure> {
    Ok(Json(state.manager.test_summary(request).await?))
}

async fn test_proxy(
    State(state): State<Shared>,
    Body(request): Body<ProxyTestRequest>,
) -> Result<Json<ProxyTestResponse>, Failure> {
    Ok(Json(
        state
            .manager
            .test_proxy(&request.url, request.target)
            .await?,
    ))
}

async fn history(
    State(state): State<Shared>,
    Params(query): Params<HistoryQuery>,
) -> Result<Json<HistoryResponse>, Failure> {
    Ok(Json(state.manager.history_page(&query).await?))
}

async fn history_predictions(
    State(state): State<Shared>,
    Params(query): Params<HistoryPredictionsQuery>,
) -> Result<Json<JournalPredictionsPage>, Failure> {
    Ok(Json(state.manager.history_predictions(&query).await?))
}

async fn history_export(
    State(state): State<Shared>,
    Params(query): Params<HistoryExportQuery>,
) -> Result<Json<HistoryExportResponse>, Failure> {
    Ok(Json(state.manager.history_export(&query).await?))
}

async fn predictions_export(
    State(state): State<Shared>,
    Params(query): Params<PredictionExportQuery>,
) -> Result<Json<PredictionExportResponse>, Failure> {
    Ok(Json(state.manager.predictions_export(&query).await?))
}

async fn strategy_history(
    State(state): State<Shared>,
    Params(query): Params<StrategyHistoryQuery>,
) -> Result<Json<StrategyHistory>, Failure> {
    Ok(Json(state.manager.strategy_history(&query).await?))
}

async fn bets_export(
    State(state): State<Shared>,
    Params(query): Params<BetsExportQuery>,
) -> Result<Json<BetsExport>, Failure> {
    Ok(Json(state.manager.bets_export(&query).await?))
}

async fn view_state(State(state): State<Shared>) -> Result<Json<ViewState>, Failure> {
    Ok(Json(state.manager.view_state()?))
}

async fn update_view_state(
    State(state): State<Shared>,
    Body(update): Body<ViewStateUpdate>,
) -> Result<StatusCode, Failure> {
    state.manager.update_view_state(update)?;

    Ok(StatusCode::NO_CONTENT)
}

async fn history_stats(
    State(state): State<Shared>,
    Params(query): Params<HistoryStatsQuery>,
) -> Result<Json<HistoryStatsResponse>, Failure> {
    Ok(Json(state.manager.history_stats(&query).await?))
}

async fn history_curve(
    State(state): State<Shared>,
    Params(query): Params<HistoryCurveQuery>,
) -> Result<Json<HistoryCurveResponse>, Failure> {
    Ok(Json(state.manager.history_curve(&query).await?))
}

async fn check_for_update(
    State(state): State<Shared>,
) -> Result<Json<UpdateCheckResponse>, Failure> {
    let available = state
        .releases
        .check(&*state.manager)
        .await
        .map_err(ErrorCode::from)?;

    Ok(Json(UpdateCheckResponse {
        check: UpdateCheck { available },
    }))
}

async fn app_info(State(state): State<Shared>) -> Json<AppInfoResponse> {
    Json(AppInfoResponse {
        app: state.info.clone(),
    })
}

async fn catalog(State(state): State<Shared>) -> Json<CatalogResponse> {
    Json(state.manager.catalog_list().await)
}

async fn logs(State(state): State<Shared>, Params(query): Params<LogsQuery>) -> Json<LogsResponse> {
    Json(state.manager.logs_page(&query))
}

async fn log_files(State(state): State<Shared>) -> Result<Json<LogFilesResponse>, Failure> {
    let dir = std::path::PathBuf::from(&state.info.logs_dir);
    let files = tokio::task::spawn_blocking(move || miner_kit::logs::log_files(&dir))
        .await
        .map_err(|_| Failure::from(ErrorCode::StorageError))?
        .map_err(|error| {
            tracing::warn!("listing the log files failed: {error}");
            Failure::from(ErrorCode::StorageError)
        })?;

    Ok(Json(LogFilesResponse { files }))
}

// ! Streamed as it is read, never held whole: a day's file can be large.
async fn log_file(
    State(state): State<Shared>,
    Params(query): Params<LogFileQuery>,
) -> Result<Response, Failure> {
    let (file, entry) =
        miner_kit::logs::open_log_file(std::path::Path::new(&state.info.logs_dir), &query.name)
            .await
            .map_err(|error| match error {
                miner_kit::logs::LogFileError::NotFound => Failure::from(ErrorCode::NotFound),
                miner_kit::logs::LogFileError::Io(error) => {
                    tracing::warn!("reading a log file failed: {error}");
                    Failure::from(ErrorCode::StorageError)
                }
            })?;
    let disposition = HeaderValue::from_str(&format!("attachment; filename=\"{}\"", entry.name))
        .map_err(|_| Failure::from(ErrorCode::NotFound))?;

    Ok((
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("text/plain; charset=utf-8"),
            ),
            (header::CONTENT_DISPOSITION, disposition),
        ],
        axum::body::Body::from_stream(tokio_util::io::ReaderStream::new(file)),
    )
        .into_response())
}

async fn requests(
    State(state): State<Shared>,
    Params(query): Params<RequestsQuery>,
) -> Result<Json<RequestsResponse>, Failure> {
    Ok(Json(state.manager.requests_page(query).await?))
}
