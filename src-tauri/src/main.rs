#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod autostart;
mod commands;
mod env;
mod events;
mod lifecycle;
mod logging;
mod open_url;
mod remote_access;
mod tray;
mod updates;

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use miner_core::api::{
    AccountStatus, AccountsFileOpening, AppInfo, AppInfoResponse, AutostartResponse,
    BetsExportQuery, CatalogResponse, ChannelResponse, ChannelsLookupResponse,
    CheckPastedTokenResponse, Command, CreateLocalApiTokenRequest, CreateLocalApiTokenResponse,
    CreateWebhookRequest, CreateWebhookResponse, DesktopEvent, ExportAccountsRequest,
    FollowsResponse, HistoryCurveQuery, HistoryCurveResponse, HistoryPredictionsQuery,
    HistoryQuery, HistoryResponse, HistoryStatsQuery, HistoryStatsResponse, ImportAccountsRequest,
    ImportTokensResponse, Installation, JournalPredictionsPage, LocalApiReach,
    LocalApiServerStatus, LogsQuery, LogsResponse, NotificationPreview, NotificationPreviewRequest,
    NotificationPreviewResponse, NotificationTest, NotificationTestRequest,
    OpenAccountsFileRequest, PredictionExportQuery, PredictionExportResponse, ProxyTestResponse,
    ProxyTestTarget, RegenerateWebhookSecretResponse, RequestsQuery, RequestsResponse,
    SearchResponse, SnapshotResponse, StartupProblem, StartupProblemResponse, StrategyHistory,
    StrategyHistoryQuery, SummaryPreviewRequest, SummaryTestRequest, UpdateWebhookRequest,
    WebhooksResponse,
};
use miner_core::config::{AccountSettingsPatch, CloseAction, LocalApiSettings};
use miner_core::error::{ApiError, ErrorCode};
use miner_core::i18n;
use miner_core::notifications::DesktopNotifier;
use miner_core::Manager;
use miner_kit::desktop::keep_awake::KeepAwake;
use miner_kit::notifications::desktop::Identity;
use tauri::{AppHandle, Emitter, Manager as _, RunEvent, WindowEvent};

use crate::env::DesktopEnv;
use crate::tray::TrayView;

use autostart::*;
use commands::*;
use events::*;
use logging::*;

pub struct AppState {
    pub manager: Arc<Manager>,
    pub webhooks: Arc<miner_server::local_api::Webhooks>,
    pub remote_access: Arc<remote_access::RemoteAccessController>,
    pub local_api_server: Arc<remote_access::LocalApiServerController>,
    pub keep_awake: KeepAwake,
    pub stopped: AtomicBool,
}

pub struct DataFolder {
    pub path: PathBuf,
    pub problem: Option<miner_core::Error>,
}

pub struct WindowShown(pub tokio::sync::watch::Sender<bool>);

pub struct SnapshotAsked(pub tokio::sync::Notify);

pub fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
        window_shown(app, true);
    }
}

pub fn window_shown(app: &AppHandle, shown: bool) {
    if let Some(state) = app.try_state::<WindowShown>() {
        state.0.send_replace(shown);
    }
}

fn configure_window(window: &tauri::WebviewWindow) {
    if let Ok(icon) = tauri::image::Image::from_bytes(include_bytes!("../icons/128x128.png")) {
        let _ = window.set_icon(icon);
    }

    #[cfg(target_os = "linux")]
    gtk::Window::set_default_icon_name("kickminer");
}

#[cfg(target_os = "linux")]
fn prepare_linux_display() {
    // ! The GTK program name becomes the Wayland app id; KWin looks up
    // "<app id>.desktop" for the icon, so it must match the product name.
    glib::set_prgname(Some("Kick Miner"));
    glib::set_application_name("Kick Miner");

    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        // ! Avoids blank windows on NVIDIA drivers.
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
}

#[cfg(not(target_os = "linux"))]
fn prepare_linux_display() {}

fn main() {
    // ! See the kit's `SELFTEST_ARG`: exits before any window, data folder, or log file is touched.
    if std::env::args().any(|arg| arg == miner_kit::desktop::updates::SELFTEST_ARG) {
        std::process::exit(0);
    }

    prepare_linux_display();

    let env = match DesktopEnv::from_env() {
        Ok(env) => env,
        Err(error) => {
            eprintln!("invalid environment: {error:#}");
            std::process::exit(2);
        }
    };

    let dir = env.data_dir.clone();
    let api_url = env.api_url;
    miner_core::account::use_site(env.site_url);
    let _ = miner_kit::fs::private_dir(&dir);
    let log_buffer = miner_kit::logs::LogBuffer::new();
    let mut file_writer = Some(miner_kit::logs::keep_file_writer(init_logging(
        &dir,
        log_buffer.clone(),
    )));

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            show_main_window(app)
        }))
        .plugin(miner_kit::desktop::autostart::plugin())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(miner_kit::desktop::updates::PendingUpdate::default())
        .manage(miner_kit::desktop::updates::FoundUpdate::default())
        .invoke_handler(tauri::generate_handler![
            snapshot,
            command,
            catalog,
            local_api_tokens,
            create_local_api_token,
            revoke_local_api_token,
            local_api_webhooks,
            create_webhook,
            update_webhook,
            delete_webhook,
            regenerate_webhook_secret,
            test_webhook,
            webhook_deliveries,
            remote_access_status,
            remote_access_start,
            remote_access_stop,
            local_api_server_status,
            local_api_server_start,
            local_api_server_stop,
            start_account_sign_in,
            check_pasted_token,
            import_tokens,
            open_accounts_file,
            import_accounts,
            lookup_channel,
            lookup_channels,
            search,
            follows,
            test_notification,
            preview_notifications,
            preview_summary,
            test_summary,
            test_proxy,
            history,
            predictions_export,
            history_predictions,
            strategy_history,
            export_bets_file,
            export_predictions_file,
            history_stats,
            history_curve,
            view_state,
            update_view_state,
            logs,
            requests,
            close_window,
            set_window_shown,
            resend_snapshot,
            app_info,
            startup_problem,
            quit,
            open_logs_directory,
            open_data_directory,
            save_journal_file,
            save_account_settings_file,
            save_accounts_file,
            open_url::open_url,
            open_url::open_campaign_link,
            autostart_status,
            set_autostart,
            keep_awake_status,
            updates::check_for_update,
            updates::found_update,
            updates::take_failed_update,
            updates::download_update,
            updates::apply_update
        ])
        .setup(move |app| {
            // ! Here, once this copy is the one instance running: another one
            // still updating keeps its files.
            miner_kit::desktop::updates::cleanup_stale_backup();

            let autostart = miner_kit::desktop::autostart::refresh(app.handle());

            tracing::info!(
                version = miner_core::VERSION,
                exe = %std::env::current_exe().map(|path| path.display().to_string()).unwrap_or_default(),
                autostart,
                install_kind = miner_kit::desktop::updates::install_kind().as_str(),
                "the app started"
            );

            let opened = Manager::open(
                &dir,
                log_buffer.clone(),
                Installation::new(miner_kit::desktop::updates::install_kind()),
                api_url,
            );

            app.manage(DataFolder {
                path: dir.clone(),
                problem: opened.as_ref().err().cloned(),
            });

            if let Some(window) = app.get_webview_window("main") {
                miner_kit::desktop::window_place::restore_and_keep(&window, &dir);
            }

            // ! An error out of `setup` would end the app before any window
            // opens (nothing at all on Windows): the window says why instead.
            let manager = match opened {
                Ok(manager) => manager,
                Err(error) => {
                    tracing::error!("the core could not start: {error}");

                    if let Some(window) = app.get_webview_window("main") {
                        configure_window(&window);
                        let _ = window.show();
                    }

                    return Ok(());
                }
            };

            // ! Both start their own tasks: inside the async runtime, which
            // `setup` itself does not run in.
            let (webhooks, controllers, keep_awake) = tauri::async_runtime::block_on(async {
                let webhooks = miner_server::local_api::webhook_dispatcher(manager.clone())?;

                webhooks.start();

                let controllers = remote_access::controllers(
                    manager.clone(),
                    webhooks.clone(),
                    AppInfo::new(&dir, &logs_dir(&dir)),
                );
                let local_api = manager.global_settings().await.local_api;

                // ! Opened again at every start while on; a port taken
                // meanwhile shows its problem in the settings, still on.
                if local_api.enabled {
                    controllers
                        .local_api_server
                        .start(local_api.port, local_api.reach)
                        .await;
                }

                let core = manager.clone();
                let keep_awake = KeepAwake::start(miner_core::APP_NAME, move |refused| {
                    if let Err(error) = core.keep_awake_answered(refused) {
                        tracing::warn!(%error, "the system's answer to staying awake not kept");
                    }
                });

                Ok::<_, miner_kit::local_api::webhooks::WebhookError>((
                    webhooks,
                    controllers,
                    keep_awake,
                ))
            })?;

            app.manage(AppState {
                manager: manager.clone(),
                webhooks,
                remote_access: controllers.remote_access,
                local_api_server: controllers.local_api_server,
                keep_awake,
                stopped: AtomicBool::new(false),
            });
            // ! `Manager::open` just built its HTTP clients the same way: this one cannot fail where those did not.
            app.manage(miner_core::updates::release_notes(miner_kit::desktop::updates::install_kind())?);
            app.manage(WindowShown(tokio::sync::watch::channel(false).0));
            app.manage(SnapshotAsked(tokio::sync::Notify::new()));

            // ! The window is created hidden (tauri.conf.json) so it never flashes on screen
            // first. A locked app password still shows it: nothing mines before the
            // password is typed, so hiding would only leave the app idle.
            let (settings, unlocked) = tauri::async_runtime::block_on(async {
                (
                    manager.global_settings().await,
                    manager.vault_status().await.unlocked,
                )
            });
            let hidden = unlocked && settings.start_minimized;
            let handle = app.handle().clone();

            tauri::async_runtime::spawn(async move {
                let event_receiver = manager.subscribe();

                manager.start().await;

                let desktop = open_desktop_notifier(&handle, &manager).await;

                tauri::async_runtime::spawn(updates::check_regularly(
                    handle.clone(),
                    manager.clone(),
                    desktop.clone(),
                ));
                forward_events(handle, manager, event_receiver, desktop).await;
            });

            tray::TRAY.install(app.handle(), i18n::resolve(&settings.language))?;

            if let Some(window) = app.get_webview_window("main") {
                configure_window(&window);
                miner_kit::desktop::apply_interface_scale(&window, settings.interface_scale);

                if !hidden {
                    let _ = window.show();
                    window_shown(app.handle(), true);
                }
            }

            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }

            if let WindowEvent::CloseRequested { api, .. } = event {
                let app = window.app_handle();

                let Some(state) = app.try_state::<AppState>() else {
                    return;
                };

                let manager = state.manager.clone();
                let action = tauri::async_runtime::block_on(async {
                    manager.global_settings().await.close_action
                });

                match action {
                    CloseAction::Tray => {
                        api.prevent_close();
                        let _ = window.hide();
                        window_shown(app, false);
                    }
                    CloseAction::Quit => {
                        api.prevent_close();
                        tauri::async_runtime::spawn(miner_kit::desktop::quit::<AppState, _>(app.clone()));
                    }
                    CloseAction::Ask => {
                        api.prevent_close();
                        let _ = window.emit(DesktopEvent::CloseRequested.name(), ());
                    }
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building the application")
        .run(move |app, event| match event {
            // ! Only an exit the app did not start itself: its own exits carry a code and
            // have already been through `quit`.
            RunEvent::ExitRequested {
                code: None, api, ..
            } => {
                api.prevent_exit();
                tauri::async_runtime::spawn(miner_kit::desktop::quit::<AppState, _>(app.clone()));
            }
            // ! `run` never returns: the log file's last lines are written here.
            RunEvent::Exit => drop(file_writer.take()),
            #[cfg(target_os = "macos")]
            RunEvent::Reopen {
                has_visible_windows: false,
                ..
            } => show_main_window(app),
            _ => {}
        });
}
