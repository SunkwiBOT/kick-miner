import type { RoutesApi } from "../bindings/RoutesApi";
import type { ServerMessageKind } from "../bindings/ServerMessageKind";
import type { ServerMessageType } from "../bindings/ServerMessageType";
import { PLATFORM_TAURI_COMMANDS } from "../../platform/api";
import type { PlatformListenersType } from "../../platform/transport";

export enum HttpMethod {
  GET = "GET",
  POST = "POST",
  DELETE = "DELETE",
}

// ! The server's route a command takes in a browser, where no desktop command exists.
export type HttpRouteType = { route: RoutesApi; method: HttpMethod };

// ! A push message only the app sends: its kind, the field it carries, and what it calls.
export type PlatformServerMessageType = {
  kind: ServerMessageKind;
  field: string;
  handle: (message: ServerMessageType, listeners: PlatformListenersType) => void;
};

const SHARED_TAURI_COMMANDS = {
  SNAPSHOT: "snapshot",
  COMMAND: "command",
  START_ACCOUNT_SIGN_IN: "start_account_sign_in",
  CHECK_PASTED_TOKEN: "check_pasted_token",
  IMPORT_TOKENS: "import_tokens",
  LOOKUP_CHANNEL: "lookup_channel",
  LOOKUP_CHANNELS: "lookup_channels",
  SEARCH: "search",
  FOLLOWS: "follows",
  TEST_NOTIFICATION: "test_notification",
  PREVIEW_NOTIFICATIONS: "preview_notifications",
  TEST_PROXY: "test_proxy",
  HISTORY: "history",
  HISTORY_PREDICTIONS: "history_predictions",
  HISTORY_STATS: "history_stats",
  HISTORY_CURVE: "history_curve",
  PREDICTIONS_EXPORT: "predictions_export",
  EXPORT_PREDICTIONS_FILE: "export_predictions_file",
  CATALOG: "catalog",
  LOGS: "logs",
  REQUESTS: "requests",
  LOCAL_API_TOKENS: "local_api_tokens",
  CREATE_LOCAL_API_TOKEN: "create_local_api_token",
  REVOKE_LOCAL_API_TOKEN: "revoke_local_api_token",
  LOCAL_API_WEBHOOKS: "local_api_webhooks",
  CREATE_WEBHOOK: "create_webhook",
  UPDATE_WEBHOOK: "update_webhook",
  DELETE_WEBHOOK: "delete_webhook",
  REGENERATE_WEBHOOK_SECRET: "regenerate_webhook_secret",
  TEST_WEBHOOK: "test_webhook",
  WEBHOOK_DELIVERIES: "webhook_deliveries",
  REMOTE_ACCESS_STATUS: "remote_access_status",
  REMOTE_ACCESS_START: "remote_access_start",
  REMOTE_ACCESS_STOP: "remote_access_stop",
  LOCAL_API_SERVER_STATUS: "local_api_server_status",
  LOCAL_API_SERVER_START: "local_api_server_start",
  LOCAL_API_SERVER_STOP: "local_api_server_stop",
  CLOSE_WINDOW: "close_window",
  SET_WINDOW_SHOWN: "set_window_shown",
  RESEND_SNAPSHOT: "resend_snapshot",
  APP_INFO: "app_info",
  STARTUP_PROBLEM: "startup_problem",
  QUIT: "quit",
  OPEN_LOGS_DIRECTORY: "open_logs_directory",
  AUTOSTART_STATUS: "autostart_status",
  SET_AUTOSTART: "set_autostart",
  OPEN_DATA_DIRECTORY: "open_data_directory",
  SAVE_JOURNAL_FILE: "save_journal_file",
  SAVE_ACCOUNT_SETTINGS_FILE: "save_account_settings_file",
  CHECK_FOR_UPDATE: "check_for_update",
  FOUND_UPDATE: "found_update",
  TAKE_FAILED_UPDATE: "take_failed_update",
  DOWNLOAD_UPDATE: "download_update",
  APPLY_UPDATE: "apply_update",
  OPEN_URL: "open_url",
  OPEN_CAMPAIGN_LINK: "open_campaign_link",
  VIEW_STATE: "view_state",
  UPDATE_VIEW_STATE: "update_view_state",
} as const;

export const TauriCommand = { ...SHARED_TAURI_COMMANDS, ...PLATFORM_TAURI_COMMANDS } as const;
export type TauriCommand = (typeof TauriCommand)[keyof typeof TauriCommand];

export enum UpdateEvent {
  PROGRESS = "UPDATE_PROGRESS",
  AVAILABLE = "UPDATE_AVAILABLE",
}

export const REQUEST_TIMEOUT_MS = 30_000;
export const RECONNECT_DELAY_MIN_MS = 1_000;
export const RECONNECT_DELAY_MAX_MS = 15_000;
// ! Revoking right after `click()` cancels the download on iOS Safari and
// some Firefox versions: a short delay lets the browser start reading it.
export const REVOKE_DOWNLOAD_URL_MS = 1_000;
