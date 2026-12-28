use std::sync::atomic::AtomicBool;

use crate::AppState;
use miner_kit::desktop::DesktopState;

impl DesktopState for AppState {
    fn stopped(&self) -> &AtomicBool {
        &self.stopped
    }

    // ! Remote access and the local API port too, not only on an explicit
    // stop: a quit, a failed update's rollback or a crash recovery must never
    // leave `cloudflared` or an embedded server running past the miner itself.
    async fn shut_down(&self) {
        self.keep_awake.stop();
        self.remote_access.stop().await;
        self.local_api_server.stop().await;
        self.manager.shutdown().await;
    }
}
