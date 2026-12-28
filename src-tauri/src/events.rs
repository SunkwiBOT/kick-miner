use super::*;

use miner_core::api::Snapshot;
use miner_kit::desktop::keep_awake::Wanted;
use miner_kit::snapshot_patch::NumberedSnapshot;
use serde::Serialize;
use serde_json::value::RawValue;

pub(super) async fn open_desktop_notifier(app: &AppHandle, manager: &Manager) -> DesktopNotifier {
    let data_dir = app.state::<DataFolder>().path.clone();

    miner_core::notifications::open_desktop(
        &data_dir,
        Identity {
            identifier: &app.config().identifier,
            dev: tauri::is_dev(),
            icon: include_bytes!("../icons/128x128.png"),
        },
        manager.requests.clone(),
        manager.install_kind(),
    )
    .await
}

// ! The whole snapshot when the window asks for it, then what changed since the last one it got.
#[derive(Default)]
struct Sent {
    number: u64,
    last: Option<NumberedSnapshot>,
}

#[derive(Clone, Serialize)]
struct WholePayload {
    number: u64,
    snapshot: Box<RawValue>,
}

#[derive(Clone, Serialize)]
struct PatchPayload {
    from: u64,
    number: u64,
    patch: Box<RawValue>,
}

impl Sent {
    fn push(&mut self, app: &AppHandle, snapshot: &Snapshot) -> serde_json::Result<()> {
        self.number += 1;

        let number = self.number;
        let next = NumberedSnapshot::new(number, snapshot)?;
        let patch = self
            .last
            .as_ref()
            .and_then(|last| Some((last.number(), next.patch_from(last)?)));

        let _ = match patch {
            Some((from, patch)) => app.emit(
                DesktopEvent::SnapshotPatch.name(),
                PatchPayload {
                    from,
                    number,
                    patch: RawValue::from_string(patch)?,
                },
            ),
            None => app.emit(
                DesktopEvent::Snapshot.name(),
                WholePayload {
                    number,
                    snapshot: RawValue::from_string(next.text().to_owned())?,
                },
            ),
        };

        self.last = Some(next);

        Ok(())
    }
}

pub(super) async fn forward_events(
    app: AppHandle,
    manager: Arc<Manager>,
    mut receiver: tokio::sync::broadcast::Receiver<miner_core::events::MinerEvent>,
    desktop: DesktopNotifier,
) {
    let window = app.state::<WindowShown>().0.subscribe();
    let asked = app.state::<SnapshotAsked>();
    let mut sent = Sent::default();
    let mut dirty = false;
    let mut held = false;
    let mut sent_unlocked: Option<bool> = None;
    let mut tray_view: Option<TrayView> = None;
    let mut summaries = manager.subscribe_summaries();
    let mut told = miner_core::notifications::told_lately();
    let mut debounce = tokio::time::interval(std::time::Duration::from_millis(
        miner_core::api::SNAPSHOT_PUSH_DEBOUNCE_MS,
    ));

    // ! One waiter kept armed between iterations, so a change signalled while
    // the loop is busy is not lost.
    let changed = manager.changed.notified();
    tokio::pin!(changed);
    changed.as_mut().enable();

    loop {
        tokio::select! {
            _ = &mut changed => {
                dirty = true;
                changed.set(manager.changed.notified());
                changed.as_mut().enable();
            }
            _ = asked.0.notified() => {
                sent.last = None;
                dirty = true;
            }
            _ = debounce.tick() => {
                if !dirty && !held {
                    continue;
                }

                let shown = *window.borrow();

                if dirty || shown {
                    dirty = false;

                    let Ok(snapshot) = manager.visible_snapshot().await else {
                        continue;
                    };
                    app.state::<AppState>().keep_awake.set(Wanted {
                        settings: snapshot.settings.keep_awake,
                        farming: snapshot.farming(),
                        reason: i18n::text(
                            i18n::resolve(&snapshot.settings.language),
                            "keep_awake_reason",
                            &[],
                        ),
                    });

                    let view = TrayView {
                        language: i18n::resolve(&snapshot.settings.language),
                        sign_in_required: snapshot
                            .accounts
                            .iter()
                            .any(|account| account.status == AccountStatus::LoginRequired),
                    };

                    if tray_view != Some(view) {
                        tray::TRAY.show(&app, tray_view, view);
                        tray_view = Some(view);
                    }

                    // ! A window hidden in the tray only gets a lock or an unlock: the rest waits until it shows.
                    if shown || sent_unlocked != Some(snapshot.vault.unlocked) {
                        sent_unlocked = Some(snapshot.vault.unlocked);
                        held = false;

                        if let Err(error) = sent.push(&app, &snapshot) {
                            tracing::warn!(%error, "snapshot not serialised");
                        }
                    } else {
                        held = true;
                    }
                }
            }
            Ok(summary) = summaries.recv() => {
                if summary.system {
                    desktop.notify(summary.notice.clone());
                }
            }
            event = receiver.recv() => match event {
                Ok(event) => {
                    let settings = manager.global_settings().await;

                    if miner_core::notifications::desktop_wanted(&settings.notifications, &event)
                        && miner_core::notifications::told_once(&mut told, &event)
                    {
                        desktop.notify(miner_core::notifications::notice(
                            event.clone(),
                            &settings,
                        ));
                    }

                    if manager.vault_status().await.unlocked {
                        let _ = app.emit(DesktopEvent::MinerEvent.name(), event);
                    }
                }
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => { dirty = true; }
                Err(_) => break,
            },
        }
    }
}
