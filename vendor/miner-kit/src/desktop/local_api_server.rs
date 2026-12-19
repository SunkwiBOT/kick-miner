// ! The desktop app's local API: the same server the Docker image runs (the
// app's `LocalApiApp`), on a port the user picks, answering local API tokens
// only, never the dashboard's password. It listens on this computer alone or
// on the local network, and closes when the app quits.

use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use socket2::{Domain, Protocol, Socket, Type};
use tokio::net::TcpListener;
use tokio::sync::{watch, Mutex};
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

use super::remote_access::RemoteServer;
use crate::local_api::listen::{LocalApiReach, LocalApiServerProblem, LocalApiServerStatus, PORTS};
use crate::server::access::Access;

const BACKLOG: i32 = 128;
const RELEASE_TRIES: u32 = 20;
const RELEASE_WAIT: Duration = Duration::from_millis(10);
const SERVER_SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(2);
// ! A documentation address (RFC 5737): connecting a UDP socket to it sends
// nothing, it only picks the interface the local network is reached through.
const ROUTE_PROBE: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1)), 9);

pub trait LocalApiApp: Send + Sync + 'static {
    type Server: RemoteServer;

    // ! The app's server state behind `access`, answering local API tokens only.
    fn server(&self, access: Access) -> Result<Self::Server, LocalApiServerProblem>;
}

struct Running<S> {
    port: u16,
    reach: LocalApiReach,
    shutdown: watch::Sender<bool>,
    state: S,
    servers: Vec<JoinHandle<()>>,
}

pub struct LocalApiServerController<A: LocalApiApp> {
    app: A,
    running: Mutex<Option<Running<A::Server>>>,
    status: watch::Sender<LocalApiServerStatus>,
    // ! Bumped by every stop and start: a server's watcher acts only on its own run.
    generation: AtomicU64,
}

impl<A: LocalApiApp> LocalApiServerController<A> {
    pub fn new(app: A) -> Arc<Self> {
        Arc::new(Self {
            app,
            running: Mutex::new(None),
            status: watch::channel(LocalApiServerStatus::stopped(None)).0,
            generation: AtomicU64::new(0),
        })
    }

    pub fn status(&self) -> LocalApiServerStatus {
        self.status.borrow().clone()
    }

    pub async fn stop(&self) {
        let mut running = self.running.lock().await;

        self.generation.fetch_add(1, Ordering::SeqCst);
        shut_down(running.take()).await;
        self.status
            .send_replace(LocalApiServerStatus::stopped(None));
    }

    // ! A port another program holds refuses the start and leaves a running
    // server as it was; the app's own port is let go only once the new one is
    // known to be free of anyone else.
    pub async fn start(self: &Arc<Self>, port: u16, reach: LocalApiReach) -> LocalApiServerStatus {
        if !PORTS.contains(&port) {
            return self.refused(LocalApiServerProblem::PortOutOfRange);
        }

        let mut running = self.running.lock().await;

        if running
            .as_ref()
            .is_some_and(|current| current.port == port && current.reach == reach)
        {
            return self.status();
        }

        let listeners = match listen(port, reach) {
            Err(LocalApiServerProblem::PortInUse)
                if running.as_ref().is_some_and(|current| current.port == port) =>
            {
                shut_down(running.take()).await;
                listen_released(port, reach).await
            }
            other => other,
        };
        let listeners = match listeners {
            Ok(listeners) => listeners,
            Err(problem) => {
                drop(running);

                return self.refused(problem);
            }
        };
        let generation = self.generation.fetch_add(1, Ordering::SeqCst) + 1;

        shut_down(running.take()).await;

        match self.serve(port, reach, listeners, generation) {
            Ok(started) => {
                *running = Some(started);

                let status = LocalApiServerStatus {
                    running: true,
                    urls: urls(port, reach),
                    ..LocalApiServerStatus::stopped(None)
                };

                self.status.send_replace(status.clone());

                status
            }
            Err(problem) => {
                drop(running);

                self.refused(problem)
            }
        }
    }

    fn refused(&self, problem: LocalApiServerProblem) -> LocalApiServerStatus {
        let mut status = self.status();

        status.problem = Some(problem);
        self.status.send_replace(status.clone());

        status
    }

    fn serve(
        self: &Arc<Self>,
        port: u16,
        reach: LocalApiReach,
        listeners: Vec<TcpListener>,
        generation: u64,
    ) -> Result<Running<A::Server>, LocalApiServerProblem> {
        let state = self.app.server(tokens_only_access())?;
        let (shutdown, stopped) = watch::channel(false);
        let ended = CancellationToken::new();
        let servers = listeners
            .into_iter()
            .map(|listener| {
                let app = state.router();
                let mut graceful = stopped.clone();
                let ended = ended.clone();

                tokio::spawn(async move {
                    let _ended = ended.drop_guard();
                    let served = axum::serve(
                        listener,
                        app.into_make_service_with_connect_info::<SocketAddr>(),
                    )
                    .with_graceful_shutdown(async move {
                        let _ = graceful.changed().await;
                    })
                    .await;

                    if let Err(error) = served {
                        tracing::warn!("the local API server stopped: {error}");
                    }
                })
            })
            .collect();
        let mut revoke_stop = stopped.clone();
        let revoked = state.end_revoked_token_sessions();

        tokio::spawn(async move {
            tokio::select! {
                () = revoked => {}
                _ = revoke_stop.changed() => {}
            }
        });
        tokio::spawn(self.clone().watch(generation, stopped, ended));

        Ok(Running {
            port,
            reach,
            shutdown,
            state,
            servers,
        })
    }

    // ! A server that ends without being stopped says so, and is not shown as running.
    async fn watch(
        self: Arc<Self>,
        generation: u64,
        mut stopped: watch::Receiver<bool>,
        ended: CancellationToken,
    ) {
        tokio::select! {
            biased;

            _ = stopped.wait_for(|stop| *stop) => return,
            () = ended.cancelled() => {}
        }

        let mut running = self.running.lock().await;

        if self.generation.load(Ordering::SeqCst) != generation {
            return;
        }

        shut_down(running.take()).await;
        self.status.send_replace(LocalApiServerStatus::stopped(Some(
            LocalApiServerProblem::ServerFailed,
        )));
    }
}

async fn shut_down<S: RemoteServer>(running: Option<Running<S>>) {
    let Some(running) = running else {
        return;
    };

    let _ = running.shutdown.send(true);
    running.state.sessions().end_all().await;

    for mut server in running.servers {
        tokio::select! {
            _ = &mut server => {}
            () = tokio::time::sleep(SERVER_SHUTDOWN_TIMEOUT) => server.abort(),
        }
    }
}

// ! No password, no trusted header, no cookie: a client signs in with its
// `mkt_…` token only (`Gate::tokens_only`). A browser page of another site
// still never reaches it: the `Host` check of the local mode stands.
fn tokens_only_access() -> Access {
    Access::Local {
        password: String::new(),
        ingress: false,
        ingress_trust: false,
        allowed_hosts: Vec::new(),
        proxy_networks: Vec::new(),
        auth_header: None,
        auth_header_display: None,
        auth_users: None,
        local_peers_only: true,
    }
}

// ! The app's own port, just closed: a process the app starts meanwhile (an
// update's self-test, `cloudflared`) holds a copy of every socket between its
// fork and its exec, so the port may stay taken a few milliseconds longer.
async fn listen_released(
    port: u16,
    reach: LocalApiReach,
) -> Result<Vec<TcpListener>, LocalApiServerProblem> {
    let mut tries = RELEASE_TRIES;

    loop {
        match listen(port, reach) {
            Err(LocalApiServerProblem::PortInUse) if tries > 1 => {
                tries -= 1;
                tokio::time::sleep(RELEASE_WAIT).await;
            }
            other => return other,
        }
    }
}

// ! The network's IPv6 address is a bonus: a computer without IPv6 still
// listens on IPv4 alone.
fn listen(port: u16, reach: LocalApiReach) -> Result<Vec<TcpListener>, LocalApiServerProblem> {
    let mut listeners = Vec::new();

    for ip in reach.listen_ips() {
        match bound(SocketAddr::new(*ip, port)) {
            Ok(listener) => listeners.push(listener),
            Err(error)
                if ip.is_ipv6()
                    && !matches!(
                        error.kind(),
                        io::ErrorKind::AddrInUse | io::ErrorKind::PermissionDenied
                    ) =>
            {
                tracing::info!("the local API listens on IPv4 only: {error}");
            }
            Err(error) => {
                tracing::warn!("the local API cannot listen on {ip} port {port}: {error}");

                return Err(match error.kind() {
                    io::ErrorKind::AddrInUse => LocalApiServerProblem::PortInUse,
                    io::ErrorKind::PermissionDenied => LocalApiServerProblem::PortRefused,
                    _ => LocalApiServerProblem::ServerFailed,
                });
            }
        }
    }

    Ok(listeners)
}

// ! An IPv6 socket of its own: a dual-stack one would take the IPv4 port too.
fn bound(address: SocketAddr) -> io::Result<TcpListener> {
    let socket = Socket::new(
        Domain::for_address(address),
        Type::STREAM,
        Some(Protocol::TCP),
    )?;

    if address.is_ipv6() {
        socket.set_only_v6(true)?;
    }

    // ! A port the app let go of a moment ago is free again at once, never
    // one another program listens on (Windows would allow that: not there).
    #[cfg(not(windows))]
    socket.set_reuse_address(true)?;
    socket.bind(&address.into())?;
    socket.listen(BACKLOG)?;
    socket.set_nonblocking(true)?;

    TcpListener::from_std(socket.into())
}

fn urls(port: u16, reach: LocalApiReach) -> Vec<String> {
    let own = std::iter::once(IpAddr::V4(Ipv4Addr::LOCALHOST));
    let network = (reach == LocalApiReach::LocalNetwork)
        .then(network_ip)
        .flatten();

    own.chain(network)
        .map(|ip| format!("http://{}", SocketAddr::new(ip, port)))
        .collect()
}

// ! The address other devices of the local network reach this computer at.
fn network_ip() -> Option<IpAddr> {
    let socket = UdpSocket::bind(SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0)).ok()?;

    socket.connect(ROUTE_PROBE).ok()?;

    Some(socket.local_addr().ok()?.ip()).filter(|ip| !ip.is_loopback() && !ip.is_unspecified())
}
