use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use miner_core::api::{ApiRoute, AppInfo, InstallKind};
use miner_core::Manager;

use miner_kit::server::access::Access;
use miner_kit::server::attempts::SignInAttempts;
use miner_kit::server::sessions::Sessions;
use miner_kit::server::supervisor::SupervisorDiscovery;
use miner_server::env::ServerEnv;
use miner_server::routes::{self, AppState};

const HEALTHCHECK_TIMEOUT: Duration = Duration::from_secs(4);
// ! How long shutdown waits, after ending every session (so every SSE and
// WebSocket loop closes itself at once), before forcing anything still
// open closed: a connection with no session on it (rare) past this point.
const SERVER_SHUTDOWN_GRACE: Duration = Duration::from_secs(2);
// ! The `kick_miner` custom component's `manifest.json` `domain`: the
// Supervisor rejects a discovery message naming any other service.
const DISCOVERY_SERVICE: &str = "kick_miner";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let env = match ServerEnv::from_env() {
        Ok(env) => env,
        Err(error) => {
            eprintln!("{}", miner_server::env::refusal_report(&error));
            std::process::exit(1);
        }
    };

    if std::env::args().nth(1).as_deref() == Some("healthcheck") {
        let host = match env.address.ip() {
            IpAddr::V4(ip) if ip.is_unspecified() => IpAddr::V4(Ipv4Addr::LOCALHOST),
            IpAddr::V6(ip) if ip.is_unspecified() => IpAddr::V6(Ipv6Addr::LOCALHOST),
            ip => ip,
        };

        let url = format!(
            "http://{}{}",
            SocketAddr::new(host, env.address.port()),
            ApiRoute::Health.path()
        );
        let healthy = reqwest::Client::builder()
            .no_proxy()
            .build()
            .unwrap_or_default()
            .get(url)
            .timeout(HEALTHCHECK_TIMEOUT)
            .send()
            .await
            .is_ok_and(|response| response.status().is_success());

        std::process::exit(if healthy { 0 } else { 1 });
    }

    for dir in [&env.data_dir, &env.log_dir] {
        miner_kit::fs::private_dir(dir)
            .with_context(|| format!("cannot create the folder {}", dir.display()))?;
    }

    let file = miner_kit::logs::daily_files(&env.log_dir)
        .with_context(|| format!("cannot write the logs in {}", env.log_dir.display()))?;
    let (file, guard) = tracing_appender::non_blocking(file);
    let _file_writer = miner_kit::logs::keep_file_writer(guard);
    let log_buffer = miner_kit::logs::LogBuffer::new();

    miner_core::logs::install(log_buffer.clone(), Some(file)).context("cannot start the logs")?;

    tracing::info!(
        version = miner_core::VERSION,
        install_kind = env.installation.kind.as_str(),
        "starting {}",
        miner_core::APP_NAME
    );

    miner_core::account::use_site(env.site_url.clone());

    let manager = Manager::open(
        &env.data_dir,
        log_buffer,
        env.installation.clone(),
        env.api_url.clone(),
    )
    .with_context(|| format!("cannot open the data in {}", env.data_dir.display()))?;

    if let Err(error) = env.settle_password(&manager) {
        eprintln!("{}", miner_server::env::refusal_report(&error));
        std::process::exit(1);
    }

    manager.set_public_dashboard(env.access.is_public());

    // ! Before any account starts: a busy port would end the process with every account just signed in to Kick, at each restart of the container.
    let listener = tokio::net::TcpListener::bind(env.address)
        .await
        .with_context(|| format!("cannot listen on {}", env.address))?;
    let releases = miner_core::updates::releases(env.installation.kind)?;

    let webhooks = miner_server::local_api::start_miner(&manager, env.vault_passphrase.as_deref())
        .await
        .with_context(|| "cannot start the webhook dispatcher")?;

    for warning in &env.warnings {
        tracing::warn!("{warning}");
    }

    if !env.frame_ancestors.is_empty() {
        tracing::info!(
            "the dashboard may also be framed by: {}",
            env.frame_ancestors.origins().join(", ")
        );
    }

    if let Some(supervisor_access) = env.supervisor_access.clone() {
        if env.installation.kind != InstallKind::HomeAssistant {
            tracing::warn!(
                "SUPERVISOR_SOCKET or SUPERVISOR_TOKEN is set but MINER_CONTAINER is not home-assistant: not announcing this app for discovery"
            );
        } else if !env.supervisor_discovery {
            tracing::info!(
                "MINER_SUPERVISOR_DISCOVERY is off: not announcing this app for discovery"
            );
        } else if let Some(host) = env.home_assistant_hostname.clone() {
            let discovery =
                SupervisorDiscovery::new(&env.data_dir, supervisor_access, DISCOVERY_SERVICE);
            let announcing = manager.clone();
            let port = env.address.port();

            tokio::spawn(async move {
                if let Err(error) = discovery.announce(&*announcing, &host, port).await {
                    tracing::warn!(%error, "could not announce this app to the Home Assistant Supervisor for discovery");
                }
            });
        } else {
            tracing::warn!(
                "SUPERVISOR_SOCKET or SUPERVISOR_TOKEN is set but the container's hostname did not validate: cannot announce this app for discovery"
            );
        }
    }

    if let Some((proxy_networks, auth_users)) = env.access.trusted_header_sources() {
        let shown: Vec<String> = proxy_networks.iter().map(ToString::to_string).collect();
        tracing::info!(
            "the trusted proxy header is read only from: {}",
            shown.join(", ")
        );

        if let Some(users) = auth_users {
            tracing::info!(
                "MINER_AUTH_USERS: {} value(s) allowed through the header",
                users.len()
            );
        }
    }

    let snapshots = miner_server::feed::snapshot_feed(manager.clone());

    snapshots.start();

    let cookie_name = routes::session_cookie_name(manager.install_id(), env.access.is_public());
    let state = Arc::new(AppState {
        manager: manager.clone(),
        snapshots,
        access: env.access,
        sessions: Sessions::default(),
        attempts: SignInAttempts::default(),
        token_attempts: SignInAttempts::default(),
        webhooks,
        releases,
        frame_ancestors: env.frame_ancestors,
        cookie_name,
        info: AppInfo::new(&env.data_dir, &env.log_dir),
        tokens_only: false,
    });

    let watched = state.clone();

    tokio::spawn(async move { watched.end_idle_sessions().await });

    tokio::spawn(state.end_revoked_token_sessions());

    let checking = state.clone();

    tokio::spawn(async move { checking.releases.check_regularly(&*checking.manager).await });

    match &state.access {
        Access::Local { .. } => tracing::info!(
            "dashboard on http://{}, over plain HTTP: keep it on your own network",
            env.address
        ),
        Access::Public { url, .. } => tracing::info!(
            "dashboard behind HTTPS at {}, answering only what the proxy forwards to {}",
            url.origin().ascii_serialization(),
            env.address
        ),
    }

    let app = routes::router(state.clone());
    let (notify_shutdown, shutdown_rx) = tokio::sync::oneshot::channel();
    let mut server = tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .with_graceful_shutdown(async {
            let _ = shutdown_rx.await;
        })
        .await
    });

    shutdown_signal().await;
    let _ = notify_shutdown.send(());

    // ! Ends every open session at once: every SSE and WebSocket loop
    // selecting on its lease closes itself immediately, instead of graceful
    // shutdown waiting on it. The grace below is only a safety net for a
    // connection with no session on it.
    state.sessions.end_all().await;

    tokio::select! {
        result = &mut server => {
            if let Ok(Err(error)) = result {
                tracing::warn!(%error, "the server stopped with an error");
            }
        }
        () = tokio::time::sleep(SERVER_SHUTDOWN_GRACE) => {
            tracing::warn!(
                "a client kept the server open past the shutdown grace period; forcing it closed"
            );
            server.abort();
        }
    }

    manager.shutdown().await;

    Ok(())
}

// ! `docker stop` sends SIGTERM: as process 1 of a container the server would
// otherwise ignore it and be killed without stopping its accounts.
async fn shutdown_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};

        match signal(SignalKind::terminate()) {
            Ok(mut terminate) => {
                tokio::select! {
                    _ = tokio::signal::ctrl_c() => {}
                    _ = terminate.recv() => {}
                }
            }
            Err(_) => {
                let _ = tokio::signal::ctrl_c().await;
            }
        }
    }

    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }

    tracing::info!("shutting down");
}
