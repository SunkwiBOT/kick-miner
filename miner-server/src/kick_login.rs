use std::net::IpAddr;
use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{DefaultBodyLimit, State};
use axum::http::{header, Extensions, HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use miner_core::api::{
    KickLoginRequest, KickLoginResponse, KickLoginRoute, KICK_LOGIN_MAX_REQUEST_VERSION,
    TOKEN_LINE_MAX_CHARS,
};
use miner_core::error::{ApiError, ErrorCode};
use miner_core::{KickLoginEntrance, Manager};
use miner_kit::server::access::{extension_origin, Access};
use miner_kit::server::gate::ClientAddress;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::routes::Shared;

// ! The session plus the nonce plus JSON punctuation: comfortably past
// either, well short of the dashboard's own 256 KiB.
const BODY_LIMIT_BYTES: usize = TOKEN_LINE_MAX_CHARS + 512;
// ! The miner draws a 32-character nonce: well past it, a bound against a stray huge value.
const NONCE_MAX_CHARS: usize = 128;

// ! Where this router listens, and so the entrance a session it lets in was opened at.
#[derive(Clone)]
pub enum KickLoginDoor {
    // ! The desktop app's temporary server: its own `127.0.0.1:<port>` `Host` only, so a page
    // rebinding a name of its own to that address is refused.
    Desktop { host: Arc<str> },
    // ! The dashboard's web server, behind its admission check (`gate::admit`).
    Dashboard(Shared),
}

// ! The entrance a dashboard request came through, as the browser reached it, or why a
// session may not be opened or sent there: Miner Connect sends a Kick session only over a hop
// nobody can read on (`Access::secure_transport`).
pub fn dashboard_entrance(
    access: &Access,
    headers: &HeaderMap,
    connection: IpAddr,
) -> Result<KickLoginEntrance, ErrorCode> {
    let host = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        .ok_or(ErrorCode::RequestBlocked)?;

    if !access.secure_transport(headers, connection) {
        return Err(ErrorCode::HttpsRequired);
    }

    Ok(KickLoginEntrance::Dashboard {
        host: host.to_ascii_lowercase(),
        ingress_user: access.ingress_user(headers, connection).map(str::to_owned),
    })
}

fn entrance(
    door: &KickLoginDoor,
    headers: &HeaderMap,
    extensions: &Extensions,
) -> Result<KickLoginEntrance, Response> {
    match door {
        KickLoginDoor::Desktop { host } => headers
            .get(header::HOST)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value.eq_ignore_ascii_case(host))
            .then_some(KickLoginEntrance::Desktop)
            .ok_or_else(refused),
        KickLoginDoor::Dashboard(state) => {
            let connection = extensions
                .get::<ClientAddress>()
                .ok_or_else(refused)?
                .connection;

            dashboard_entrance(&state.access, headers, connection)
                .map_err(|code| failure(status_of(code), code))
        }
    }
}

#[derive(Clone)]
struct KickLoginState {
    manager: Arc<Manager>,
    door: KickLoginDoor,
}

// ! Every refusal of this router: `{ "code": … }` alone, like the dashboard's
// own (`routes::Failure`), whether it is mounted there or runs standalone.
fn failure(status: StatusCode, code: ErrorCode) -> Response {
    (status, Json(ApiError::new(code))).into_response()
}

fn refused() -> Response {
    failure(StatusCode::FORBIDDEN, ErrorCode::RequestBlocked)
}

fn not_found() -> Response {
    failure(StatusCode::NOT_FOUND, ErrorCode::NotFound)
}

// ! axum's own refusal of a body (not JSON, too large, another shape) is
// plain text: an invalid request instead. Only its status is logged: serde's
// text can quote the Kick session back.
fn invalid_request(rejection: &JsonRejection) -> Response {
    tracing::debug!("kick login body refused: {}", rejection.status());
    failure(StatusCode::BAD_REQUEST, ErrorCode::InvalidRequest)
}

// ! The one POST route Miner Connect and its userscript call, identical on
// every install: the session's nonce and the Kick session. Mounted as-is in
// the full dashboard router (`routes::router`: the server, the Home Assistant
// app, the desktop app's remote access) and as the *entire* router of the
// desktop app's temporary, 127.0.0.1-only server (`src-tauri`'s `kick_login`
// module), which has no session of its own.
//
// ! Headers below are this router's own, not inherited from the dashboard's
// (this is also the desktop temp server's *entire* router, which has none):
// JSON answers only, so nothing may run, load or frame anything here.
pub fn kick_login_router(manager: Arc<Manager>, door: KickLoginDoor) -> Router {
    Router::new()
        .route(KickLoginRoute::Submit.path(), post(submit))
        .fallback(|| async { not_found() })
        .method_not_allowed_fallback(|| async { not_found() })
        .layer(DefaultBodyLimit::max(BODY_LIMIT_BYTES))
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_FRAME_OPTIONS,
            HeaderValue::from_static("DENY"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::REFERRER_POLICY,
            HeaderValue::from_static("no-referrer"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            HeaderName::from_static("x-robots-tag"),
            HeaderValue::from_static("noindex, nofollow"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            HeaderName::from_static("content-security-policy"),
            HeaderValue::from_static("default-src 'none'; frame-ancestors 'none'"),
        ))
        .with_state(KickLoginState { manager, door })
}

// ! A page of a website always names itself in `Origin` on a POST: only a
// browser extension's own origin (Miner Connect, a userscript manager) or no
// `Origin` at all (a userscript manager that sends none, a non-browser client)
// gets past, the same rule as the dashboard's own admission check
// (`miner_kit::server::access::extension_origin`), here on the desktop
// server too.
fn origin_allowed(headers: &HeaderMap) -> bool {
    headers.get(header::ORIGIN).is_none() || extension_origin(headers).is_some()
}

async fn submit(
    State(state): State<KickLoginState>,
    headers: HeaderMap,
    extensions: Extensions,
    request: Result<Json<KickLoginRequest>, JsonRejection>,
) -> Response {
    if !origin_allowed(&headers) {
        return refused();
    }

    let entrance = match entrance(&state.door, &headers, &extensions) {
        Ok(entrance) => entrance,
        Err(response) => return response,
    };

    let request = match request {
        Ok(Json(request)) => request,
        Err(rejection) => return invalid_request(&rejection),
    };

    if request.nonce.is_empty() || request.nonce.len() > NONCE_MAX_CHARS {
        return failure(StatusCode::CONFLICT, ErrorCode::KickLoginNotArmed);
    }

    // ! A newer Miner Connect than this build understands: refused without touching the
    // nonce, so a resend once this miner is updated can still use it (mirrors the session's
    // own `UPDATE_REQUIRED`, read on Miner Connect's side when the miner is the newer one).
    if request.v > KICK_LOGIN_MAX_REQUEST_VERSION {
        return failure(
            StatusCode::UPGRADE_REQUIRED,
            ErrorCode::KickLoginProtocolTooNew,
        );
    }

    match state
        .manager
        .finish_kick_login(&entrance, &request.nonce, &request.session)
        .await
    {
        Ok(signed_in) => Json(KickLoginResponse {
            account_id: signed_in.account_id,
        })
        .into_response(),
        Err(error) => {
            let code = ApiError::from(error).code;

            failure(status_of(code), code)
        }
    }
}

fn status_of(code: ErrorCode) -> StatusCode {
    match code {
        ErrorCode::KickLoginNotArmed => StatusCode::CONFLICT,
        ErrorCode::InvalidToken => StatusCode::UNPROCESSABLE_ENTITY,
        ErrorCode::HttpsRequired | ErrorCode::RequestBlocked => StatusCode::FORBIDDEN,
        // ! Every other code the manager can answer here is unexpected
        // (network/storage trouble): never 502/504, same reasoning as the
        // dashboard's own `routes::failure::status_of`.
        _ => StatusCode::FAILED_DEPENDENCY,
    }
}
