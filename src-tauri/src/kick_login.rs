use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use miner_core::config::KICK_LOGIN_DEFAULT_PORT;
use miner_core::error::Error;
use miner_core::Manager;
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;

// ! Axum 0.8.9's `serve` sets no header-read timeout of its own: a client
// that sends a partial request line would otherwise keep graceful shutdown
// waiting forever once it starts. The clock below only starts once shutdown
// is actually requested, bounding `stop()` and the watcher's own disarm the
// same way.
const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(3);
// ! How often the watcher below polls the manager's own armed state: the
// webview may be crashed, reloaded, or the window hidden to tray, so this
// does not depend on it at all.
const WATCH_INTERVAL: Duration = Duration::from_secs(2);

struct Running {
    cancel: CancellationToken,
    // ! `tauri::async_runtime::JoinHandle` has no `is_finished`: this flag,
    // set from inside the task right before it returns, is what
    // `ensure_started_on` checks instead to tell a server that stopped
    // itself (the watcher below) from one still actually listening.
    finished: Arc<AtomicBool>,
    task: tauri::async_runtime::JoinHandle<()>,
    watcher: tauri::async_runtime::JoinHandle<()>,
}

// ! The desktop side of the browser extension's sign-in: a real HTTP server
// (the extension runs in the user's own browser, not this app's webview),
// bound to 127.0.0.1 only, started while armed and stopped on disarm —
// never left listening between arming windows.
#[derive(Default)]
pub struct KickLoginServer(Mutex<Option<Running>>);

impl KickLoginServer {
    pub async fn ensure_started(&self, manager: Arc<Manager>) -> Result<(), Error> {
        self.ensure_started_on(manager, KICK_LOGIN_DEFAULT_PORT)
            .await
    }

    // ! Split out of `ensure_started` so a test can bind an OS-assigned port
    // instead of racing the real, fixed `KICK_LOGIN_DEFAULT_PORT` (also the
    // seam an advanced "change the port" setting would call through later).
    async fn ensure_started_on(&self, manager: Arc<Manager>, port: u16) -> Result<(), Error> {
        let mut running = self.0.lock().await;

        if let Some(current) = running.as_ref() {
            let still_running =
                !current.finished.load(Ordering::Acquire) && !current.cancel.is_cancelled();

            if still_running {
                return Ok(());
            }
        }

        // ! Reached when nothing is bound, or the previous task is finished
        // or already cancelled (the watcher disarmed it, or `stop()`'s own
        // shutdown raced a fresh arm): waited out here instead of just
        // dropped, so the port is actually free by the time `bind` below
        // runs rather than racing the old task's own teardown.
        if let Some(current) = running.take() {
            current.watcher.abort();
            let _ = current.task.await;
        }

        let listener = tokio::net::TcpListener::bind(("127.0.0.1", port))
            .await
            .map_err(|_| Error::KickLoginPortBusy(port))?;

        let router = miner_server::kick_login::kick_login_router(
            manager.clone(),
            miner_server::kick_login::KickLoginDoor::Desktop {
                host: format!("127.0.0.1:{port}").into(),
            },
        );
        let cancel = CancellationToken::new();
        let shutdown = cancel.clone();
        let shutdown_timeout = cancel.clone();
        let finished = Arc::new(AtomicBool::new(false));
        let task_finished = finished.clone();

        let task = tauri::async_runtime::spawn(async move {
            let serve = axum::serve(listener, router.into_make_service())
                .with_graceful_shutdown(async move { shutdown.cancelled().await });

            // ! `serve` is awaited with no deadline of its own, so the
            // listener stays bound for the whole arming window instead of
            // dying 3 s after it starts.
            // The 3 s clock only starts once `shutdown` is actually
            // cancelled: if graceful shutdown does not finish within it,
            // the sleep branch wins instead and the `select!` drops `serve`:
            // axum spawns each connection as its own task, so this frees
            // the listener but does not itself close one already in
            // flight; only the port is guaranteed free, the same way
            // `abort()` would only guarantee the task stops.
            tokio::select! {
                _ = serve => {}
                _ = async {
                    shutdown_timeout.cancelled().await;
                    tokio::time::sleep(SHUTDOWN_TIMEOUT).await;
                } => {}
            }

            task_finished.store(true, Ordering::Release);
        });

        // ! Owns the lifetime from the Rust side: success (`finish_kick_login`
        // disarming itself), the dialog's own `disarmKickLogin`, the vault
        // locking, a dashboard logout or the 10-minute deadline all show up
        // here the same way, through `Manager::kick_login_status`, with no
        // dependency on the webview staying alive to tell this server to stop.
        let watch_cancel = cancel.clone();
        let watcher = tauri::async_runtime::spawn(async move {
            // ! Starts one interval after binding, not immediately: a plain
            // `interval()`'s first `tick()` resolves at once, so an
            // immediate check could see `arm_kick_login` not having run yet
            // (it starts this server first) and cancel a server that is
            // only *becoming* armed.
            let mut ticker = tokio::time::interval_at(
                tokio::time::Instant::now() + WATCH_INTERVAL,
                WATCH_INTERVAL,
            );

            loop {
                ticker.tick().await;

                if watch_cancel.is_cancelled() {
                    break;
                }

                if !manager.kick_login_status().armed {
                    watch_cancel.cancel();
                    break;
                }
            }
        });

        *running = Some(Running {
            cancel,
            finished,
            task,
            watcher,
        });

        Ok(())
    }

    // ! Waits for the listening task to actually end, not just for the
    // cancellation signal to be sent: the socket is free again by the time
    // this returns, so a later `ensure_started` can rebind the same port
    // right away instead of racing the old task's own teardown.
    pub async fn stop(&self) {
        if let Some(running) = self.0.lock().await.take() {
            running.cancel.cancel();
            running.watcher.abort();
            let _ = running.task.await;
        }
    }
}
