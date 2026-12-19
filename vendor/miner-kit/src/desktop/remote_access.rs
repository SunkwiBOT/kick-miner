// ! Remote access: the desktop app embeds the same web server the Docker
// image runs (the app's `RemoteApp`), started only when the user turns this
// on and sets its password. Cloudflare Quick Tunnel and Tailscale are never installed by
// the app: `cloudflared` or `tailscale` must already be on `PATH`, and
// Tailscale's own configuration (`tailscale serve`, ACLs) is left alone.
// Neither tool runs before the user starts remote access: the panel only
// looks them up (`locate`).

use std::future::Future;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use ipnet::IpNet;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::TcpListener;
use tokio::process::{Child, Command};
use tokio::sync::{watch, Mutex};
use tokio_util::sync::CancellationToken;
use url::Url;

use crate::remote_access::{RemoteAccessMethod, RemoteAccessProblem, RemoteAccessStatus};
use crate::server::access::{Access, PASSWORD_MIN_CHARS};
use crate::server::sessions::Sessions;

// ! One session's server, as the app builds it: a cheap handle on its state.
pub trait RemoteServer: Clone + Send + Sync + 'static {
    fn sessions(&self) -> &Sessions;

    fn router(&self) -> axum::Router;

    // ! The auto-lock of cookie sessions, and the end of a revoked token's
    // open streams: without them, neither would apply to this server.
    fn end_idle_sessions(&self) -> impl Future<Output = ()> + Send + 'static;

    fn end_revoked_token_sessions(&self) -> impl Future<Output = ()> + Send + 'static;
}

pub trait RemoteApp: Send + Sync + 'static {
    type Server: RemoteServer;

    // ! The app's server state behind `access`, for one session.
    fn server(&self, access: Access) -> Result<Self::Server, RemoteAccessProblem>;
}

struct Tool {
    name: &'static str,
    // ! The subject of the Authenticode certificate the vendor signs its
    // Windows binary with (what Tailscale's own updater checks too).
    #[cfg(windows)]
    publisher: &'static str,
}

const CLOUDFLARED: Tool = Tool {
    name: "cloudflared",
    #[cfg(windows)]
    publisher: "Cloudflare, Inc.",
};
const TAILSCALE: Tool = Tool {
    name: "tailscale",
    #[cfg(windows)]
    publisher: "Tailscale Inc.",
};
// ! `cloudflared` prints its address within a few seconds when Cloudflare
// answers; past this, it is stuck (offline, blocked) and is stopped.
const QUICK_TUNNEL_START_TIMEOUT: Duration = Duration::from_secs(30);
// ! Cloudflare's edge is the only hop that appends to `X-Forwarded-For`
// before `cloudflared` hands the request over on loopback.
const QUICK_TUNNEL_TRUSTED_HOPS: usize = 1;
// ! Bounds how long "Stop remote access" waits for the server task's
// graceful shutdown before aborting it, after every session has already
// been ended (`Sessions::end_all`): a safety net for a connection with no
// session on it, not the open SSE/WebSocket streams themselves.
const SERVER_SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(2);

// ! Resolved here rather than by `Command::new(name)`: on Windows that
// searches the app's own folder first, so a `cloudflared.exe` dropped beside
// the portable exe in Downloads would run. Only absolute `PATH` entries
// count, on Windows never the app's folder and only a binary its vendor
// signed. (A Linux package installs the app in `/usr/bin`, beside the tools.)
fn locate(tool: &Tool) -> Option<PathBuf> {
    locate_in(tool, &std::env::var_os("PATH")?)
}

fn locate_in(tool: &Tool, path: &std::ffi::OsStr) -> Option<PathBuf> {
    let file = format!("{}{}", tool.name, std::env::consts::EXE_SUFFIX);
    #[cfg(windows)]
    let app_dir = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent()?.canonicalize().ok());
    #[cfg(not(windows))]
    let app_dir: Option<PathBuf> = None;
    let found = std::env::split_paths(path)
        .filter(|dir| dir.is_absolute())
        .filter(|dir| app_dir.is_none() || dir.canonicalize().ok() != app_dir)
        .map(|dir| dir.join(&file))
        .find(|path| runnable(path))?;

    #[cfg(windows)]
    if !authenticode::signed_by(&found, tool.publisher) {
        tracing::warn!(
            "{} is not signed by {}: remote access does not run it",
            found.display(),
            tool.publisher
        );

        return None;
    }

    Some(found)
}

#[cfg(unix)]
fn runnable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;

    std::fs::metadata(path)
        .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn runnable(path: &Path) -> bool {
    path.is_file()
}

// ! `kill_on_drop` only runs if this process's async runtime is still alive
// to drop the `Child` handle: a hard crash (SIGKILL, power loss) skips every
// Rust destructor and leaves `cloudflared` running, open, long after the
// miner itself is gone. `PR_SET_PDEATHSIG` is the Linux kernel's own
// equivalent, asked for in the child right before it execs `cloudflared`:
// the moment this process's thread group leader dies, for any reason, the
// kernel sends the child this signal itself, no Rust code involved. Other
// systems have no such flag and rely on `kill_on_drop` and the quit path.
#[cfg(target_os = "linux")]
fn die_with_parent(command: &mut Command) {
    // ! Sound: `prctl` only touches the child's own death-signal flag, set
    // after `fork` and before `exec`; nothing here allocates, locks, or
    // touches shared state, the only operations async-signal-safety allows
    // at this point.
    unsafe {
        command.pre_exec(|| {
            if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) != 0 {
                return Err(std::io::Error::last_os_error());
            }

            Ok(())
        });
    }
}

#[cfg(not(target_os = "linux"))]
fn die_with_parent(_command: &mut Command) {}

#[cfg(windows)]
mod authenticode {
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;
    use std::ptr::{null, null_mut};

    use windows_sys::Win32::Foundation::HANDLE;
    use windows_sys::Win32::Security::Cryptography::{
        CertGetNameStringW, CERT_NAME_SIMPLE_DISPLAY_TYPE,
    };
    use windows_sys::Win32::Security::WinTrust::{
        WTHelperGetProvSignerFromChain, WTHelperProvDataFromStateData, WinVerifyTrustEx,
        WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_DATA_0, WINTRUST_FILE_INFO,
        WTD_CHOICE_FILE, WTD_REVOKE_NONE, WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY,
        WTD_UI_NONE,
    };

    // ! A valid embedded signature chaining to a trusted root, whose leaf
    // certificate names `publisher`. Revocation is not checked: it would go
    // online each time the panel opens.
    pub(super) fn signed_by(path: &Path, publisher: &str) -> bool {
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
        let mut file = WINTRUST_FILE_INFO {
            cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
            pcwszFilePath: wide.as_ptr(),
            ..Default::default()
        };
        let mut data = WINTRUST_DATA {
            cbStruct: size_of::<WINTRUST_DATA>() as u32,
            dwUIChoice: WTD_UI_NONE,
            fdwRevocationChecks: WTD_REVOKE_NONE,
            dwUnionChoice: WTD_CHOICE_FILE,
            Anonymous: WINTRUST_DATA_0 { pFile: &mut file },
            dwStateAction: WTD_STATEACTION_VERIFY,
            ..Default::default()
        };
        let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
        // ! Sound: `data` and `file` outlive both calls, `wide` is
        // NUL-terminated, and the state the first call opens is closed by the
        // second whatever the outcome.
        let subject = unsafe {
            let verified = WinVerifyTrustEx(null_mut(), &mut action, &mut data) == 0;
            let subject = if verified {
                signer_subject(data.hWVTStateData)
            } else {
                None
            };

            data.dwStateAction = WTD_STATEACTION_CLOSE;
            WinVerifyTrustEx(null_mut(), &mut action, &mut data);

            subject
        };

        subject.as_deref() == Some(publisher)
    }

    // ! Sound: `state` is the open state data of a successful verification.
    unsafe fn signer_subject(state: HANDLE) -> Option<String> {
        let provider = WTHelperProvDataFromStateData(state);

        if provider.is_null() {
            return None;
        }

        let signer = WTHelperGetProvSignerFromChain(provider, 0, 0, 0);

        if signer.is_null() || (*signer).csCertChain == 0 || (*signer).pasCertChain.is_null() {
            return None;
        }

        let certificate = (*(*signer).pasCertChain).pCert;
        let length = CertGetNameStringW(
            certificate,
            CERT_NAME_SIMPLE_DISPLAY_TYPE,
            0,
            null(),
            null_mut(),
            0,
        );

        if length <= 1 {
            return None;
        }

        let mut name = vec![0u16; length as usize];

        CertGetNameStringW(
            certificate,
            CERT_NAME_SIMPLE_DISPLAY_TYPE,
            0,
            null(),
            name.as_mut_ptr(),
            length,
        );

        Some(String::from_utf16_lossy(&name[..name.len() - 1]))
    }
}

// ! `cloudflared`'s quick-tunnel address appears on one stderr line once the
// tunnel is up, among connector logs: the one `https://…trycloudflare.com`
// substring on that line, nothing else on it trusted.
fn parse_quick_tunnel_url(line: &str) -> Option<String> {
    let start = line.find("https://")?;
    let candidate = &line[start..];
    let end = candidate
        .find(|c: char| c.is_whitespace() || c == '"' || c == '|')
        .unwrap_or(candidate.len());
    let url = &candidate[..end];

    url.ends_with(".trycloudflare.com").then(|| url.to_owned())
}

struct TailnetSelf {
    name: String,
    ip: Ipv4Addr,
}

// ! `tailscale status --json`'s own entry for this machine: its MagicDNS
// name (a trailing dot is the DNS root, not part of what anyone types) and
// its tailnet IPv4 address, the only interface the server then listens on.
fn tailnet_self(status_json: &str) -> Option<TailnetSelf> {
    let value: serde_json::Value = serde_json::from_str(status_json).ok()?;
    let own = value.get("Self")?;
    let name = own.get("DNSName")?.as_str()?.trim_end_matches('.');
    let ip = own
        .get("TailscaleIPs")?
        .as_array()?
        .iter()
        .filter_map(|ip| ip.as_str()?.parse::<Ipv4Addr>().ok())
        .next()?;

    (!name.is_empty()).then(|| TailnetSelf {
        name: name.to_owned(),
        ip,
    })
}

struct RunningSession<S> {
    // ! `watch`, not `oneshot`: axum's own graceful shutdown, this
    // server's idle and token-revocation watchers and the session's own
    // watcher (which holds `cloudflared`) all wait on the same stop signal.
    shutdown: watch::Sender<bool>,
    // ! So `shut_down` can end every open session at once before waiting
    // on the server task: every SSE and WebSocket loop closes itself
    // immediately instead of graceful shutdown waiting on it.
    state: S,
    server: tokio::task::JoinHandle<()>,
}

struct Started<S> {
    running: RunningSession<S>,
    cloudflared: Option<Child>,
    // ! Cancelled when the server task ends, however it ends.
    server_ended: CancellationToken,
    url: String,
}

struct Shared<S> {
    status: watch::Sender<RemoteAccessStatus>,
    running: Mutex<Option<RunningSession<S>>>,
    // ! One start or stop at a time: two starts racing would each install a
    // session, and the first one's server would keep listening unseen.
    changing: Mutex<()>,
    // ! Bumped by every `shut_down`: a session's watcher acts only on its
    // own session, never on the one started after it.
    generation: AtomicU64,
}

pub struct RemoteAccessController<A: RemoteApp> {
    app: A,
    shared: Arc<Shared<A::Server>>,
}

impl<S: RemoteServer> Shared<S> {
    async fn shut_down(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);

        let Some(running) = self.running.lock().await.take() else {
            return;
        };

        // ! Signalled first: the session's watcher kills `cloudflared` at
        // once, so a dashboard already open through the tunnel stops
        // receiving the moment "Stop remote access" runs.
        let _ = running.shutdown.send(true);

        // ! Ends every open session at once: every SSE and WebSocket loop
        // selecting on its lease closes itself immediately, instead of
        // graceful shutdown waiting on it. The bounded wait below is only
        // a safety net for a connection with no session on it.
        running.state.sessions().end_all().await;

        let mut server = running.server;

        tokio::select! {
            _ = &mut server => {}
            () = tokio::time::sleep(SERVER_SHUTDOWN_TIMEOUT) => {
                server.abort();
            }
        }
    }

    // ! The address is shown only while it works: `cloudflared` exiting or
    // the server stopping on its own ends the session and says why.
    async fn watch(
        self: Arc<Self>,
        generation: u64,
        mut stopped: watch::Receiver<bool>,
        mut cloudflared: Option<Child>,
        server_ended: CancellationToken,
    ) {
        let exited = async {
            match cloudflared.as_mut() {
                Some(child) => {
                    let _ = child.wait().await;
                }
                None => std::future::pending().await,
            }
        };
        let problem = tokio::select! {
            biased;

            _ = stopped.wait_for(|stop| *stop) => None,
            () = exited => Some(RemoteAccessProblem::CloudflaredFailed),
            () = server_ended.cancelled() => Some(RemoteAccessProblem::ServerFailed),
        };

        if let Some(child) = cloudflared.as_mut() {
            let _ = child.kill().await;
        }

        let Some(problem) = problem else {
            return;
        };
        let _one_at_a_time = self.changing.lock().await;

        if self.generation.load(Ordering::SeqCst) != generation {
            return;
        }

        tracing::warn!("remote access stopped on its own: {problem:?}");
        self.shut_down().await;
        self.status.send_replace(idle_status(Some(problem)));
    }
}

impl<A: RemoteApp> RemoteAccessController<A> {
    pub fn new(app: A) -> Arc<Self> {
        Arc::new(Self {
            app,
            shared: Arc::new(Shared {
                status: watch::channel(idle_status(None)).0,
                running: Mutex::new(None),
                changing: Mutex::new(()),
                generation: AtomicU64::new(0),
            }),
        })
    }

    // ! Looks the tools up now, not when the app starts: nothing about them
    // is read before the user opens the panel.
    pub fn status(&self) -> RemoteAccessStatus {
        RemoteAccessStatus {
            cloudflared_available: locate(&CLOUDFLARED).is_some(),
            tailscale_available: locate(&TAILSCALE).is_some(),
            ..self.shared.status.borrow().clone()
        }
    }

    pub async fn stop(&self) {
        let _one_at_a_time = self.shared.changing.lock().await;

        self.shared.shut_down().await;
        self.shared.status.send_replace(idle_status(None));
    }

    // ! A refused password leaves a running session as it was.
    pub async fn start(&self, method: RemoteAccessMethod, password: String) -> RemoteAccessStatus {
        if password.chars().count() < PASSWORD_MIN_CHARS {
            return RemoteAccessStatus {
                problem: Some(RemoteAccessProblem::PasswordTooShort),
                ..self.status()
            };
        }

        let _one_at_a_time = self.shared.changing.lock().await;

        self.shared.shut_down().await;

        let started = match method {
            RemoteAccessMethod::CloudflareQuickTunnel => self.start_quick_tunnel(password).await,
            RemoteAccessMethod::Tailscale => self.start_tailscale(password).await,
        };
        let status = match started {
            Ok(started) => self.keep(method, started).await,
            Err(problem) => idle_status(Some(problem)),
        };

        self.shared.status.send_replace(status);

        self.status()
    }

    // ! Under `changing`: the session runs, watched, until a stop, the next
    // start or its own end.
    async fn keep(
        &self,
        method: RemoteAccessMethod,
        started: Started<A::Server>,
    ) -> RemoteAccessStatus {
        let generation = self.shared.generation.load(Ordering::SeqCst);
        let stopped = started.running.shutdown.subscribe();

        *self.shared.running.lock().await = Some(started.running);
        tokio::spawn(self.shared.clone().watch(
            generation,
            stopped,
            started.cloudflared,
            started.server_ended,
        ));

        RemoteAccessStatus {
            method: Some(method),
            url: Some(started.url),
            ..idle_status(None)
        }
    }

    async fn start_quick_tunnel(
        &self,
        password: String,
    ) -> Result<Started<A::Server>, RemoteAccessProblem> {
        let listener = bind(IpAddr::V4(Ipv4Addr::LOCALHOST)).await?;
        let port = local_port(&listener)?;
        let program = locate(&CLOUDFLARED).ok_or(RemoteAccessProblem::CloudflaredFailed)?;
        let mut command = Command::new(program);
        command
            .args([
                "tunnel",
                "--no-autoupdate",
                "--url",
                &format!(
                    "http://{}",
                    SocketAddr::new(Ipv4Addr::LOCALHOST.into(), port)
                ),
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        die_with_parent(&mut command);

        let mut cloudflared = command.spawn().map_err(|error| {
            tracing::warn!("cloudflared did not start: {error}");
            RemoteAccessProblem::CloudflaredFailed
        })?;
        let stderr = cloudflared
            .stderr
            .take()
            .ok_or(RemoteAccessProblem::CloudflaredFailed)?;
        let mut lines = BufReader::new(stderr).lines();
        let found = tokio::time::timeout(QUICK_TUNNEL_START_TIMEOUT, async {
            while let Ok(Some(line)) = lines.next_line().await {
                if let Some(url) = parse_quick_tunnel_url(&line) {
                    return Some(url);
                }
            }

            None
        })
        .await
        .ok()
        .flatten();
        let Some(address) = found else {
            tracing::warn!("cloudflared gave no quick tunnel address");

            return Err(RemoteAccessProblem::CloudflaredFailed);
        };
        let url = Url::parse(&address).map_err(|_| RemoteAccessProblem::CloudflaredFailed)?;

        // ! Read to the end: `cloudflared` keeps logging, and a full pipe
        // would block it, tunnel included.
        tokio::spawn(async move { while let Ok(Some(_)) = lines.next_line().await {} });

        // ! Every visitor reaches the server from `cloudflared` on loopback:
        // only the public mode reads each one's own address (sign-in lockout,
        // token allowlists) from `X-Forwarded-For`, and sets `Secure` cookies.
        let access = Access::Public {
            url: Box::new(url),
            password,
            trusted_hops: QUICK_TUNNEL_TRUSTED_HOPS,
            proxy_networks: vec![
                IpNet::from(IpAddr::V4(Ipv4Addr::LOCALHOST)),
                IpNet::from(IpAddr::V6(Ipv6Addr::LOCALHOST)),
            ],
            auth_header: None,
            auth_header_display: None,
            auth_users: None,
        };
        let mut started = self.serve(listener, access, address)?;

        started.cloudflared = Some(cloudflared);

        Ok(started)
    }

    async fn start_tailscale(
        &self,
        password: String,
    ) -> Result<Started<A::Server>, RemoteAccessProblem> {
        let program = locate(&TAILSCALE).ok_or(RemoteAccessProblem::TailscaleUnavailable)?;
        let output = Command::new(program)
            .args(["status", "--json"])
            .stdin(Stdio::null())
            .output()
            .await
            .ok()
            .filter(|output| output.status.success())
            .ok_or(RemoteAccessProblem::TailscaleUnavailable)?;
        let own = tailnet_self(&String::from_utf8_lossy(&output.stdout))
            .ok_or(RemoteAccessProblem::TailscaleNoAddress)?;
        let listener = bind(IpAddr::V4(own.ip)).await?;
        let port = local_port(&listener)?;
        let url = format!("http://{}:{port}", own.name);

        self.serve(
            listener,
            Access::Local {
                password,
                ingress: false,
                ingress_trust: false,
                // ! The address shown to the user; its tailnet IP is a
                // literal, admitted anyway.
                allowed_hosts: vec![own.name.to_ascii_lowercase()],
                proxy_networks: Vec::new(),
                auth_header: None,
                auth_header_display: None,
                auth_users: None,
                local_peers_only: false,
            },
            url,
        )
    }

    fn serve(
        &self,
        listener: TcpListener,
        access: Access,
        url: String,
    ) -> Result<Started<A::Server>, RemoteAccessProblem> {
        let state = self.app.server(access)?;
        let app = state.router();
        let (shutdown, stopped) = watch::channel(false);
        let mut graceful_stop = stopped.clone();
        let server_ended = CancellationToken::new();
        let ended = server_ended.clone();
        let server = tokio::spawn(async move {
            let _ended = ended.drop_guard();
            let served = axum::serve(
                listener,
                app.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .with_graceful_shutdown(async move {
                let _ = graceful_stop.changed().await;
            })
            .await;

            if let Err(error) = served {
                tracing::warn!("the remote access server stopped: {error}");
            }
        });

        let mut idle_stop = stopped.clone();
        let idling = state.end_idle_sessions();

        tokio::spawn(async move {
            tokio::select! {
                () = idling => {}
                _ = idle_stop.changed() => {}
            }
        });

        let mut revoke_stop = stopped;
        let revoked = state.end_revoked_token_sessions();

        tokio::spawn(async move {
            tokio::select! {
                () = revoked => {}
                _ = revoke_stop.changed() => {}
            }
        });

        Ok(Started {
            running: RunningSession {
                shutdown,
                state,
                server,
            },
            cloudflared: None,
            server_ended,
            url,
        })
    }
}

// ! The tools' availability is filled in by `status`, when it is asked for.
fn idle_status(problem: Option<RemoteAccessProblem>) -> RemoteAccessStatus {
    RemoteAccessStatus {
        method: None,
        url: None,
        problem,
        cloudflared_available: false,
        tailscale_available: false,
        password_min_chars: PASSWORD_MIN_CHARS as u32,
    }
}

async fn bind(ip: IpAddr) -> Result<TcpListener, RemoteAccessProblem> {
    TcpListener::bind(SocketAddr::new(ip, 0))
        .await
        .map_err(|error| {
            tracing::warn!("remote access cannot listen on {ip}: {error}");
            RemoteAccessProblem::ServerFailed
        })
}

fn local_port(listener: &TcpListener) -> Result<u16, RemoteAccessProblem> {
    listener
        .local_addr()
        .map(|address| address.port())
        .map_err(|_| RemoteAccessProblem::ServerFailed)
}
