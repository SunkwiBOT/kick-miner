// ! Shown with `notify-rust` directly: the Tauri notification plugin only
// forwards an icon name, so it cannot show a picture on Windows or macOS.

use std::path::{Path, PathBuf};

use super::browser::body;
use super::images::ImageCache;
use super::{picture, Brand, Error, Notice, Result};
use crate::requests::{RequestKind, RequestLog};
use crate::App;

pub struct DesktopNotifier<K: RequestKind> {
    app: &'static str,
    brand: &'static Brand,
    images: Option<ImageCache<K>>,
    // ! The app's own icon as a file: the icon theme only knows it once the
    // app is installed, and a dev run would show a "missing icon" mark.
    icon: Option<String>,
    #[cfg(windows)]
    app_id: Option<String>,
}

impl<K: RequestKind> Clone for DesktopNotifier<K> {
    fn clone(&self) -> Self {
        Self {
            app: self.app,
            brand: self.brand,
            images: self.images.clone(),
            icon: self.icon.clone(),
            #[cfg(windows)]
            app_id: self.app_id.clone(),
        }
    }
}

// ! Where the app shows itself: its identifier, whether it runs from a dev
// build, and its icon.
pub struct Identity<'a> {
    pub identifier: &'a str,
    pub dev: bool,
    pub icon: &'a [u8],
}

impl<K: RequestKind> DesktopNotifier<K> {
    pub async fn open(
        data_dir: &Path,
        identity: Identity<'_>,
        app: &App,
        brand: &'static Brand,
        requests: RequestLog<K>,
        picture_kind: K,
    ) -> Self {
        let Identity {
            identifier,
            dev,
            icon,
        } = identity;

        register(identifier, dev);

        let icon_path = data_dir.join("cache").join("app-icon.png");
        let icon = match tokio::fs::create_dir_all(data_dir.join("cache")).await {
            Ok(()) => tokio::fs::write(&icon_path, icon)
                .await
                .ok()
                .and_then(|()| icon_path.to_str().map(str::to_owned)),
            Err(_) => None,
        };
        let images = match ImageCache::open(data_dir, app, brand, requests, picture_kind).await {
            Ok(images) => Some(images),
            Err(error) => {
                tracing::warn!(%error, "notification pictures are unavailable");
                None
            }
        };

        Self {
            app: app.name,
            brand,
            images,
            icon,
            #[cfg(windows)]
            app_id: installed().then(|| identifier.to_owned()),
        }
    }

    pub fn notify(&self, notice: Notice) {
        let this = self.clone();

        tokio::spawn(async move {
            let image = this.image(&notice).await;

            if let Err(error) = this.show(&notice, image.as_deref()).await {
                tracing::warn!(%error, "desktop notification failed");
            }
        });
    }

    pub async fn show(&self, notice: &Notice, image: Option<&Path>) -> Result<()> {
        let mut notification = notify_rust::Notification::new();
        let redact = self.brand.redact;

        notification
            .appname(self.app)
            .summary(&redact(&notice.label))
            .body(&as_text(&redact(&body(notice))));

        match &self.icon {
            Some(icon) => notification.icon(icon),
            None => notification.auto_icon(),
        };

        if let Some(image) = image.and_then(image_path) {
            notification.image_path(&image);
        }

        #[cfg(windows)]
        if let Some(app_id) = &self.app_id {
            notification.app_id(app_id);
        }

        deliver(notification).await
    }

    async fn image(&self, notice: &Notice) -> Option<PathBuf> {
        let url = picture(self.brand, &notice.context)?;

        match self.images.as_ref()?.fetch(url).await {
            Ok(path) => Some(path),
            Err(error) => {
                tracing::debug!(%error, "notification shown without its picture");
                None
            }
        }
    }
}

// ! A Linux notification server reads the body as markup: a chat line's `<a href>` or `&` must stay plain text there.
fn as_text(body: &str) -> String {
    if cfg!(all(unix, not(target_os = "macos"))) {
        body.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    } else {
        body.to_owned()
    }
}

// ! What `image_path` takes: a `file://` URI for the Linux hint, as the
// notification specification asks, a plain path on Windows and macOS.
fn image_path(path: &Path) -> Option<String> {
    if cfg!(all(unix, not(target_os = "macos"))) {
        url::Url::from_file_path(path).ok().map(String::from)
    } else {
        path.to_str().map(str::to_owned)
    }
}

// ! Linux and the BSDs send on one long-lived bus connection, since GNOME
// closes a notification once the connection that sent it goes away.
async fn deliver(notification: notify_rust::Notification) -> Result<()> {
    #[cfg(all(unix, not(target_os = "macos"), feature = "zbus"))]
    if bus::send(&notification).await {
        return Ok(());
    }

    tokio::task::spawn_blocking(move || notification.show().map(drop))
        .await
        .map_err(failed)?
        .map_err(failed)
}

fn failed(error: impl std::fmt::Display) -> Error {
    Error::failed(format!("desktop notification: {error}"))
}

// ! macOS shows notifications under one application, chosen once. A dev run
// borrows Terminal's identity, as the Tauri plugin does.
#[cfg(target_os = "macos")]
fn register(identifier: &str, dev: bool) {
    static ONCE: std::sync::Once = std::sync::Once::new();

    ONCE.call_once(|| {
        let _ = notify_rust::set_application(if dev {
            "com.apple.Terminal"
        } else {
            identifier
        });
    });
}

#[cfg(not(target_os = "macos"))]
fn register(_identifier: &str, _dev: bool) {}

// ! Windows: a toast carries the app's identity only for the installed app; a
// build run from `target\debug` or `target\release` has none registered.
#[cfg(windows)]
fn installed() -> bool {
    let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
    else {
        return false;
    };

    !(dir.ends_with(Path::new("target").join("debug"))
        || dir.ends_with(Path::new("target").join("release")))
}

#[cfg(all(unix, not(target_os = "macos"), feature = "zbus"))]
mod bus {
    use std::collections::HashMap;

    use notify_rust::Hint;
    use tokio::sync::OnceCell;
    use zbus::Variant;

    const NAME: &str = "org.freedesktop.Notifications";
    const PATH: &str = "/org/freedesktop/Notifications";

    // ! Built on the app's Tokio runtime, which keeps driving it between notifications.
    async fn connection() -> Option<&'static zbus::Connection> {
        static CONNECTION: OnceCell<zbus::Connection> = OnceCell::const_new();

        CONNECTION
            .get_or_try_init(zbus::Connection::session)
            .await
            .ok()
    }

    pub async fn send(notification: &notify_rust::Notification) -> bool {
        let Some(connection) = connection().await else {
            return false;
        };
        let hints: HashMap<&str, Variant<'_>> = notification
            .hints
            .iter()
            .filter_map(|hint| match hint {
                Hint::ImagePath(path) => Some(("image-path", Variant::from(path.as_str()))),
                _ => None,
            })
            .collect();
        let sent = connection
            .call_method(
                Some(NAME),
                PATH,
                Some(NAME),
                "Notify",
                &(
                    &notification.appname,
                    0u32,
                    &notification.icon,
                    &notification.summary,
                    &notification.body,
                    &notification.actions,
                    hints,
                    -1i32,
                ),
            )
            .await;

        if let Err(error) = &sent {
            tracing::debug!(%error, "notification bus refused, retrying on a new connection");
        }

        sent.is_ok()
    }
}
