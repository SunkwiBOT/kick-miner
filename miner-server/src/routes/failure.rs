use super::*;

pub(super) fn status_of(code: ErrorCode) -> StatusCode {
    match code {
        ErrorCode::Unauthorized | ErrorCode::WrongPassword => StatusCode::UNAUTHORIZED,
        ErrorCode::WrongPassphrase
        | ErrorCode::HttpsRequired
        | ErrorCode::ForwardedForRequired
        | ErrorCode::ProxyNotLocal
        | ErrorCode::HostNotAllowed
        | ErrorCode::CrossSiteRequest
        | ErrorCode::UpdateSignatureRefused
        | ErrorCode::OpenUrlRefused
        | ErrorCode::MissingPermission
        | ErrorCode::AppOnly => StatusCode::FORBIDDEN,
        ErrorCode::InvalidRequest => StatusCode::BAD_REQUEST,
        ErrorCode::NotFound | ErrorCode::UnknownAccount | ErrorCode::UnknownChannel => {
            StatusCode::NOT_FOUND
        }
        ErrorCode::VaultLocked => StatusCode::LOCKED,
        ErrorCode::PassphraseRequired
        | ErrorCode::GameAccountNotLinked
        | ErrorCode::KickLoginNotArmed
        | ErrorCode::KickLoginPortBusy
        | ErrorCode::ProxyUnreadable
        | ErrorCode::AccountSignedOut => StatusCode::CONFLICT,
        // ! Mirrors `kick_login`'s own `status_of`: a request past this build's own maximum
        // supported protocol version.
        ErrorCode::KickLoginProtocolTooNew => StatusCode::UPGRADE_REQUIRED,
        ErrorCode::InvalidProxy
        | ErrorCode::InvalidStreamerLogin
        | ErrorCode::OwnChannel
        | ErrorCode::InvalidToken
        | ErrorCode::InvalidTemplate
        | ErrorCode::WebhookLocalAddress => StatusCode::UNPROCESSABLE_ENTITY,
        // ! Never 502 or 504: Cloudflare puts its own page in their place.
        ErrorCode::NetworkError
        | ErrorCode::DataBlocked
        | ErrorCode::KickUnavailable
        | ErrorCode::KickRejected
        | ErrorCode::InvalidResponse
        | ErrorCode::SessionExpired
        | ErrorCode::NotificationFailed
        | ErrorCode::WatchSocketBlocked
        | ErrorCode::WatchSocketUnreachable
        | ErrorCode::RequestBlocked
        | ErrorCode::AccountUnreachable
        | ErrorCode::AccountRefused => StatusCode::FAILED_DEPENDENCY,
        ErrorCode::CatalogRateLimited
        | ErrorCode::TooManyAttempts
        | ErrorCode::ActionRateLimited => StatusCode::TOO_MANY_REQUESTS,
        ErrorCode::NotSupported => StatusCode::NOT_IMPLEMENTED,
        ErrorCode::StorageError
        | ErrorCode::NewerData
        | ErrorCode::InvalidVault
        | ErrorCode::UpdateInstallFailed
        | ErrorCode::ServerUnreachable
        | ErrorCode::OpenUrlFailed
        | ErrorCode::UnknownError => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

pub struct Failure(ApiError);

impl From<ErrorCode> for Failure {
    fn from(code: ErrorCode) -> Self {
        Self(ApiError::new(code))
    }
}

impl From<miner_core::Error> for Failure {
    fn from(error: miner_core::Error) -> Self {
        Self(ApiError::from(error))
    }
}

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        miner_kit::server::gate::failure::<AppState>(self.0.code)
    }
}
