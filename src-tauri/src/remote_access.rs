use std::future::Future;
use std::sync::Arc;

use miner_core::api::{AppInfo, LocalApiServerProblem, RemoteAccessProblem};
use miner_core::Manager;
use miner_kit::desktop::local_api_server::LocalApiApp;
use miner_kit::desktop::remote_access::{RemoteApp, RemoteServer};
use miner_kit::server::access::Access;
use miner_kit::server::attempts::SignInAttempts;
use miner_kit::server::framing::FrameAncestors;
use miner_kit::server::sessions::Sessions;
use miner_server::feed::SnapshotFeed;
use miner_server::local_api::Webhooks;
use miner_server::routes::{self, AppState};

pub type RemoteAccessController = miner_kit::desktop::remote_access::RemoteAccessController<Remote>;
pub type LocalApiServerController =
    miner_kit::desktop::local_api_server::LocalApiServerController<Remote>;

// ! The embedded dashboard server remote access and the local API port
// start: the Docker image's, over one snapshot feed.
#[derive(Clone)]
pub struct Remote {
    manager: Arc<Manager>,
    webhooks: Arc<Webhooks>,
    snapshots: Arc<SnapshotFeed>,
    info: AppInfo,
}

pub struct Controllers {
    pub remote_access: Arc<RemoteAccessController>,
    pub local_api_server: Arc<LocalApiServerController>,
}

pub fn controllers(manager: Arc<Manager>, webhooks: Arc<Webhooks>, info: AppInfo) -> Controllers {
    let snapshots = miner_server::feed::snapshot_feed(manager.clone());

    snapshots.start();

    let remote = Remote {
        manager,
        webhooks,
        snapshots,
        info,
    };

    Controllers {
        remote_access: RemoteAccessController::new(remote.clone()),
        local_api_server: LocalApiServerController::new(remote),
    }
}

#[derive(Clone)]
pub struct Server(Arc<AppState>);

impl RemoteServer for Server {
    fn sessions(&self) -> &Sessions {
        &self.0.sessions
    }

    fn router(&self) -> axum::Router {
        routes::router(self.0.clone())
    }

    fn end_idle_sessions(&self) -> impl Future<Output = ()> + Send + 'static {
        let state = self.0.clone();

        async move { state.end_idle_sessions().await }
    }

    fn end_revoked_token_sessions(&self) -> impl Future<Output = ()> + Send + 'static {
        self.0.end_revoked_token_sessions()
    }
}

impl Remote {
    fn state(&self, access: Access, tokens_only: bool) -> Option<Server> {
        let releases = miner_core::updates::releases(self.manager.install_kind())
            .map_err(|error| tracing::warn!("the embedded server: {error}"))
            .ok()?;
        let cookie_name =
            routes::session_cookie_name(self.manager.install_id(), access.is_public());

        Some(Server(Arc::new(AppState {
            manager: self.manager.clone(),
            snapshots: self.snapshots.clone(),
            access,
            cookie_name,
            sessions: Sessions::default(),
            attempts: SignInAttempts::default(),
            token_attempts: SignInAttempts::default(),
            webhooks: self.webhooks.clone(),
            releases,
            frame_ancestors: FrameAncestors::default(),
            info: self.info.clone(),
            tokens_only,
        })))
    }
}

impl RemoteApp for Remote {
    type Server = Server;

    fn server(&self, access: Access) -> Result<Server, RemoteAccessProblem> {
        self.state(access, false)
            .ok_or(RemoteAccessProblem::ServerFailed)
    }
}

impl LocalApiApp for Remote {
    type Server = Server;

    fn server(&self, access: Access) -> Result<Server, LocalApiServerProblem> {
        self.state(access, true)
            .ok_or(LocalApiServerProblem::ServerFailed)
    }
}
