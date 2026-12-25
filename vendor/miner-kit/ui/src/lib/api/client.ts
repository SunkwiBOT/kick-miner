import { downloadFile } from "./download";
import { JournalExportView } from "../journal/journal.constants";
import { LocalApiPermission } from "../bindings/LocalApiPermission";
import { ServerMessageKind } from "../bindings/ServerMessageKind";
import { SocketClose } from "../bindings/SocketClose";

import type { AppInfoType } from "../bindings/AppInfoType";
import type { AvailableUpdateType } from "../bindings/AvailableUpdateType";
import type { AuthResponseType } from "../bindings/AuthResponseType";
import type { AuthStatusType } from "../bindings/AuthStatusType";
import type { ChannelQueryType } from "../bindings/ChannelQueryType";
import type { ChannelsLookupRequestType } from "../bindings/ChannelsLookupRequestType";
import type { ChannelsLookupResponseType } from "../bindings/ChannelsLookupResponseType";
import type { ChannelType } from "../bindings/ChannelType";
import type { CloseAction } from "../bindings/CloseAction";
import type { CommandType } from "../bindings/CommandType";
import type { DashboardLoginRequestType } from "../bindings/DashboardLoginRequestType";
import { DesktopEvent } from "../bindings/DesktopEvent";
import type { AccountSignInType } from "../bindings/AccountSignInType";
import type { ErrorApiMessage } from "../bindings/ErrorApiMessage";
import type { FollowsQueryType } from "../bindings/FollowsQueryType";
import type { HistoryPredictionsQueryType } from "../bindings/HistoryPredictionsQueryType";
import type { HistoryPredictionsResponseType } from "../bindings/HistoryPredictionsResponseType";
import type { HistoryQueryType } from "../bindings/HistoryQueryType";
import type { HistoryResponseType } from "../bindings/HistoryResponseType";
import type { HistoryStatsQueryType } from "../bindings/HistoryStatsQueryType";
import type { HistoryStatsResponseType } from "../bindings/HistoryStatsResponseType";
import type { HistoryCurveQueryType } from "../bindings/HistoryCurveQueryType";
import type { HistoryCurveResponseType } from "../bindings/HistoryCurveResponseType";
import type { AccountSettingsPatchType } from "../bindings/AccountSettingsPatchType";
import type { CheckPastedTokenRequestType } from "../bindings/CheckPastedTokenRequestType";
import type { ImportTokensFlowViewType } from "../bindings/ImportTokensFlowViewType";
import type { ImportTokensRequestType } from "../bindings/ImportTokensRequestType";
import type { TokenCheckType } from "../bindings/TokenCheckType";
import type { LogsQueryType } from "../bindings/LogsQueryType";
import type { CatalogResponseType } from "../bindings/CatalogResponseType";
import type { LogsResponseType } from "../bindings/LogsResponseType";
import type { MinerEventType } from "../bindings/MinerEventType";
import type { NotificationPreviewEntryType } from "../bindings/NotificationPreviewEntryType";
import type { LocalApiSwitchRequestType } from "../bindings/LocalApiSwitchRequestType";
import type { NotificationPreviewRequestType } from "../bindings/NotificationPreviewRequestType";
import type { NotificationTestRequestType } from "../bindings/NotificationTestRequestType";
import type { NotificationTestType } from "../bindings/NotificationTestType";
import type { PredictionExportQueryType } from "../bindings/PredictionExportQueryType";
import type { PredictionExportResponseType } from "../bindings/PredictionExportResponseType";
import type { ProxyTestRequestType } from "../bindings/ProxyTestRequestType";
import type { RequestsQueryType } from "../bindings/RequestsQueryType";
import type { RequestsResponseType } from "../bindings/RequestsResponseType";
import type { SearchQueryType } from "../bindings/SearchQueryType";
import type { SearchResponseType } from "../bindings/SearchResponseType";
import { ExportFormat } from "../bindings/ExportFormat";
import { RoutesApi } from "../bindings/RoutesApi";
import type { ServerMessageType } from "../bindings/ServerMessageType";
import type { BrowserNoticeType } from "../bindings/BrowserNoticeType";
import type { SnapshotType } from "../bindings/SnapshotType";
import type { StartupProblemType } from "../bindings/StartupProblemType";
import type { ViewStateType } from "../bindings/ViewStateType";
import type { ViewStateUpdateType } from "../bindings/ViewStateUpdateType";
import type { UpdateCheckResponseType } from "../bindings/UpdateCheckResponseType";
import type { LocalApiTokenViewType } from "../bindings/LocalApiTokenViewType";
import type { CreateLocalApiTokenRequestType } from "../bindings/CreateLocalApiTokenRequestType";
import type { CreateLocalApiTokenResponseType } from "../bindings/CreateLocalApiTokenResponseType";
import type { WebhookViewType } from "../bindings/WebhookViewType";
import type { CreateWebhookRequestType } from "../bindings/CreateWebhookRequestType";
import type { CreateWebhookResponseType } from "../bindings/CreateWebhookResponseType";
import type { UpdateWebhookRequestType } from "../bindings/UpdateWebhookRequestType";
import type { RegenerateWebhookSecretResponseType } from "../bindings/RegenerateWebhookSecretResponseType";
import type { WebhookDeliveryType } from "../bindings/WebhookDeliveryType";
import type { RemoteAccessStatusType } from "../bindings/RemoteAccessStatusType";
import type { RemoteAccessMethod } from "../bindings/RemoteAccessMethod";
import type { LocalApiReach } from "../bindings/LocalApiReach";
import type { LocalApiServerStatusType } from "../bindings/LocalApiServerStatusType";
import type { ProxyTestTarget } from "../bindings/ProxyTestTarget";
import {
  PLATFORM_DESKTOP_LISTENS,
  PLATFORM_PROXY_TARGET,
  PLATFORM_ROUTES,
  PLATFORM_SERVER_MESSAGES,
  type PlatformListenersType,
} from "../../platform/transport";
import {
  HttpMethod,
  type HttpRouteType,
  RECONNECT_DELAY_MAX_MS,
  RECONNECT_DELAY_MIN_MS,
  TauriCommand,
  UpdateEvent,
} from "./api.constants";
import { basePath, http } from "./http";
import { PatchedSnapshot, type SnapshotPatchType } from "../state/snapshot-patch";
import { invoke, isTauri, listen, listenUpdate } from "./tauri";
import { DEMO_MODE } from "../demo/demo.constants";
import { demoAuthStatus, demoStartupProblem, demoSubscribe, demoTransport } from "$demo-runtime";
import type {
  ArgumentsType,
  TauriCommandsType,
  FailedUpdateType,
  UnsubscribeType,
  UpdateProgressType,
} from "./tauri";

// ! The push channel's shared messages, then the app's own (`platform/transport.ts`).
export type ListenersType = PlatformListenersType & {
  onSnapshot: (snapshot: SnapshotType) => void;
  onEvent: (event: MinerEventType) => void;
  onConnection: (connected: boolean) => void;
  onSessionEnded: () => void;
  onNotice: (notice: BrowserNoticeType) => void;
};

type HttpBodyType = { params?: object; data?: unknown; signal?: AbortSignal };

const ROUTES = {
  [TauriCommand.APP_INFO]: { route: RoutesApi.APP, method: HttpMethod.GET },
  [TauriCommand.SNAPSHOT]: { route: RoutesApi.SNAPSHOT, method: HttpMethod.GET },
  [TauriCommand.COMMAND]: { route: RoutesApi.COMMAND, method: HttpMethod.POST },
  ...PLATFORM_ROUTES,
  [TauriCommand.START_ACCOUNT_SIGN_IN]: {
    route: RoutesApi.SITE_ACCOUNT_SIGN_IN,
    method: HttpMethod.POST,
  },
  [TauriCommand.CHECK_PASTED_TOKEN]: {
    route: RoutesApi.LOGIN_FLOW_CHECK_TOKEN,
    method: HttpMethod.POST,
  },
  [TauriCommand.IMPORT_TOKENS]: {
    route: RoutesApi.LOGIN_FLOW_IMPORT_TOKENS,
    method: HttpMethod.POST,
  },
  [TauriCommand.LOOKUP_CHANNEL]: { route: RoutesApi.CHANNEL, method: HttpMethod.GET },
  [TauriCommand.SEARCH]: { route: RoutesApi.SEARCH, method: HttpMethod.GET },
  [TauriCommand.LOOKUP_CHANNELS]: { route: RoutesApi.CHANNELS_LOOKUP, method: HttpMethod.POST },
  [TauriCommand.FOLLOWS]: { route: RoutesApi.FOLLOWS, method: HttpMethod.GET },
  [TauriCommand.TEST_NOTIFICATION]: {
    route: RoutesApi.NOTIFICATIONS_TEST,
    method: HttpMethod.POST,
  },
  [TauriCommand.PREVIEW_NOTIFICATIONS]: {
    route: RoutesApi.NOTIFICATIONS_PREVIEW,
    method: HttpMethod.POST,
  },
  [TauriCommand.TEST_PROXY]: { route: RoutesApi.PROXY_TEST, method: HttpMethod.POST },
  [TauriCommand.HISTORY]: { route: RoutesApi.HISTORY, method: HttpMethod.GET },
  [TauriCommand.HISTORY_STATS]: { route: RoutesApi.HISTORY_STATS, method: HttpMethod.GET },
  [TauriCommand.HISTORY_PREDICTIONS]: {
    route: RoutesApi.HISTORY_PREDICTIONS,
    method: HttpMethod.GET,
  },
  [TauriCommand.HISTORY_CURVE]: { route: RoutesApi.HISTORY_CURVE, method: HttpMethod.GET },
  [TauriCommand.PREDICTIONS_EXPORT]: {
    route: RoutesApi.PREDICTIONS_EXPORT,
    method: HttpMethod.GET,
  },
  [TauriCommand.CATALOG]: { route: RoutesApi.CATALOG, method: HttpMethod.GET },
  [TauriCommand.LOGS]: { route: RoutesApi.LOGS, method: HttpMethod.GET },
  [TauriCommand.REQUESTS]: { route: RoutesApi.REQUESTS, method: HttpMethod.GET },
  [TauriCommand.LOCAL_API_TOKENS]: { route: RoutesApi.LOCAL_API_TOKENS, method: HttpMethod.GET },
  [TauriCommand.CREATE_LOCAL_API_TOKEN]: {
    route: RoutesApi.LOCAL_API_TOKENS,
    method: HttpMethod.POST,
  },
  [TauriCommand.REVOKE_LOCAL_API_TOKEN]: {
    route: RoutesApi.LOCAL_API_TOKENS_REVOKE,
    method: HttpMethod.POST,
  },
  [TauriCommand.LOCAL_API_WEBHOOKS]: {
    route: RoutesApi.LOCAL_API_WEBHOOKS,
    method: HttpMethod.GET,
  },
  [TauriCommand.CREATE_WEBHOOK]: { route: RoutesApi.LOCAL_API_WEBHOOKS, method: HttpMethod.POST },
  [TauriCommand.UPDATE_WEBHOOK]: {
    route: RoutesApi.LOCAL_API_WEBHOOKS_UPDATE,
    method: HttpMethod.POST,
  },
  [TauriCommand.DELETE_WEBHOOK]: {
    route: RoutesApi.LOCAL_API_WEBHOOKS_DELETE,
    method: HttpMethod.POST,
  },
  [TauriCommand.REGENERATE_WEBHOOK_SECRET]: {
    route: RoutesApi.LOCAL_API_WEBHOOKS_REGENERATE_SECRET,
    method: HttpMethod.POST,
  },
  [TauriCommand.TEST_WEBHOOK]: {
    route: RoutesApi.LOCAL_API_WEBHOOKS_TEST,
    method: HttpMethod.POST,
  },
  [TauriCommand.WEBHOOK_DELIVERIES]: {
    route: RoutesApi.LOCAL_API_WEBHOOKS_DELIVERIES,
    method: HttpMethod.GET,
  },
  [TauriCommand.VIEW_STATE]: { route: RoutesApi.VIEW_STATE, method: HttpMethod.GET },
  [TauriCommand.UPDATE_VIEW_STATE]: {
    route: RoutesApi.VIEW_STATE_UPDATE,
    method: HttpMethod.POST,
  },
} satisfies Partial<Record<TauriCommand, HttpRouteType>>;

export type RoutedCommandType = keyof typeof ROUTES;

export const transport = async <K extends RoutedCommandType>(
  command: K,
  request: HttpBodyType,
  ...args: ArgumentsType<K>
): Promise<TauriCommandsType[K]["result"]> => {
  if (DEMO_MODE) {
    return (await demoTransport(command, request)) as TauriCommandsType[K]["result"];
  }

  if (isTauri()) {
    return invoke(command, ...args);
  }

  const { route, method } = ROUTES[command];
  const response = await http<TauriCommandsType[K]["result"]>(route, { method, ...request });

  return response.data;
};

export const fetchSnapshot = async (): Promise<SnapshotType> =>
  (await transport(TauriCommand.SNAPSHOT, {})).snapshot;

export const sendCommand = async (command: CommandType): Promise<void> => {
  await transport(TauriCommand.COMMAND, { data: command }, { command });
};

export const startAccountSignIn = async (): Promise<AccountSignInType<ErrorApiMessage>> =>
  (await transport(TauriCommand.START_ACCOUNT_SIGN_IN, {})).sign_in;

export const checkPastedToken = async (
  token: string,
  signal?: AbortSignal,
): Promise<TokenCheckType> =>
  (
    await transport(
      TauriCommand.CHECK_PASTED_TOKEN,
      { data: { token } satisfies CheckPastedTokenRequestType, signal },
      { token },
    )
  ).check;

export const startImportTokens = async (
  tokens: string[],
  settings: AccountSettingsPatchType,
  applyExistingSettings: boolean,
): Promise<ImportTokensFlowViewType> =>
  (
    await transport(
      TauriCommand.IMPORT_TOKENS,
      {
        data: {
          tokens,
          settings,
          apply_existing_settings: applyExistingSettings,
        } satisfies ImportTokensRequestType,
      },
      { tokens, settings, applyExistingSettings },
    )
  ).import;

export const lookupChannel = async (login: string): Promise<ChannelType> =>
  (
    await transport(
      TauriCommand.LOOKUP_CHANNEL,
      { params: { login } satisfies ChannelQueryType },
      { login },
    )
  ).channel;

export const searchPlatform = async (query: string): Promise<SearchResponseType> =>
  transport(TauriCommand.SEARCH, { params: { query } satisfies SearchQueryType }, { query });

export const lookupChannels = async (logins: string[]): Promise<ChannelsLookupResponseType> =>
  transport(
    TauriCommand.LOOKUP_CHANNELS,
    { data: { logins } satisfies ChannelsLookupRequestType },
    { logins },
  );

export const fetchFollows = async (accountId: string): Promise<ChannelType[]> =>
  (
    await transport(
      TauriCommand.FOLLOWS,
      { params: { account_id: accountId } satisfies FollowsQueryType },
      { accountId },
    )
  ).channels;

export const testNotificationTarget = async (
  request: NotificationTestRequestType,
): Promise<NotificationTestType> =>
  transport(TauriCommand.TEST_NOTIFICATION, { data: request }, { request });

export const previewNotifications = async (
  request: NotificationPreviewRequestType,
): Promise<NotificationPreviewEntryType[]> =>
  (await transport(TauriCommand.PREVIEW_NOTIFICATIONS, { data: request }, { request })).previews;

export const testProxy = async (
  url: string,
  target: ProxyTestTarget = PLATFORM_PROXY_TARGET,
): Promise<number> =>
  (
    await transport(
      TauriCommand.TEST_PROXY,
      { data: { url, target } satisfies ProxyTestRequestType },
      { url, target },
    )
  ).latency_ms;

export const fetchHistory = async (query: HistoryQueryType): Promise<HistoryResponseType> =>
  transport(TauriCommand.HISTORY, { params: query }, { query });

export const fetchHistoryPredictions = async (
  query: HistoryPredictionsQueryType,
): Promise<HistoryPredictionsResponseType> =>
  transport(TauriCommand.HISTORY_PREDICTIONS, { params: query }, { query });

export const fetchViewState = async (): Promise<ViewStateType> =>
  transport(TauriCommand.VIEW_STATE, {});

export const updateViewState = async (update: ViewStateUpdateType): Promise<void> => {
  await transport(TauriCommand.UPDATE_VIEW_STATE, { data: update }, { update });
};

export const fetchHistoryStats = async (
  query: HistoryStatsQueryType,
): Promise<HistoryStatsResponseType> =>
  transport(TauriCommand.HISTORY_STATS, { params: query }, { query });

export const fetchHistoryCurve = async (
  query: HistoryCurveQueryType,
): Promise<HistoryCurveResponseType> =>
  transport(TauriCommand.HISTORY_CURVE, { params: query }, { query });

export const fetchPredictionsExport = async (
  query: PredictionExportQueryType,
): Promise<PredictionExportResponseType> =>
  transport(TauriCommand.PREDICTIONS_EXPORT, { params: query }, { query });

export const fetchCatalog = async (): Promise<CatalogResponseType> =>
  transport(TauriCommand.CATALOG, {});

export const fetchLogs = async (query: LogsQueryType): Promise<LogsResponseType> =>
  transport(TauriCommand.LOGS, { params: query }, { query });

export const fetchRequests = async (query: RequestsQueryType): Promise<RequestsResponseType> =>
  transport(TauriCommand.REQUESTS, { params: query }, { query });

export const fetchLocalApiTokens = async (): Promise<LocalApiTokenViewType[]> =>
  (await transport(TauriCommand.LOCAL_API_TOKENS, {})).tokens;

export const createLocalApiToken = async (
  request: CreateLocalApiTokenRequestType,
): Promise<CreateLocalApiTokenResponseType> =>
  transport(TauriCommand.CREATE_LOCAL_API_TOKEN, { data: request }, { request });

export const revokeLocalApiToken = async (id: string): Promise<void> => {
  await transport(TauriCommand.REVOKE_LOCAL_API_TOKEN, { data: { id } }, { id });
};

export const fetchWebhooks = async (): Promise<WebhookViewType[]> =>
  (await transport(TauriCommand.LOCAL_API_WEBHOOKS, {})).webhooks;

export const createWebhook = async (
  request: CreateWebhookRequestType,
): Promise<CreateWebhookResponseType> =>
  transport(TauriCommand.CREATE_WEBHOOK, { data: request }, { request });

export const updateWebhook = async (request: UpdateWebhookRequestType): Promise<void> => {
  await transport(TauriCommand.UPDATE_WEBHOOK, { data: request }, { request });
};

export const deleteWebhook = async (id: string): Promise<void> => {
  await transport(TauriCommand.DELETE_WEBHOOK, { data: { id } }, { id });
};

export const regenerateWebhookSecret = async (
  id: string,
): Promise<RegenerateWebhookSecretResponseType> =>
  transport(TauriCommand.REGENERATE_WEBHOOK_SECRET, { data: { id } }, { id });

export const testWebhook = async (id: string): Promise<WebhookDeliveryType> =>
  transport(TauriCommand.TEST_WEBHOOK, { data: { id } }, { id });

export const fetchWebhookDeliveries = async (id: string): Promise<WebhookDeliveryType[]> =>
  (await transport(TauriCommand.WEBHOOK_DELIVERIES, { params: { id } }, { id })).deliveries;

export const fetchRemoteAccessStatus = async (): Promise<RemoteAccessStatusType> =>
  invoke(TauriCommand.REMOTE_ACCESS_STATUS);

export const startRemoteAccess = async (
  method: RemoteAccessMethod,
  password: string,
): Promise<RemoteAccessStatusType> =>
  invoke(TauriCommand.REMOTE_ACCESS_START, { method, password });

export const stopRemoteAccess = async (): Promise<RemoteAccessStatusType> =>
  invoke(TauriCommand.REMOTE_ACCESS_STOP);

export const fetchLocalApiServerStatus = async (): Promise<LocalApiServerStatusType> =>
  invoke(TauriCommand.LOCAL_API_SERVER_STATUS);

export const startLocalApiServer = async (
  port: number,
  reach: LocalApiReach,
): Promise<LocalApiServerStatusType> =>
  invoke(TauriCommand.LOCAL_API_SERVER_START, { port, reach });

export const stopLocalApiServer = async (): Promise<LocalApiServerStatusType> =>
  invoke(TauriCommand.LOCAL_API_SERVER_STOP);

// ! A server's own switch; the desktop window opens and closes its port instead.
export const switchLocalApi = async (enabled: boolean): Promise<void> => {
  await http<null>(RoutesApi.LOCAL_API_SWITCH, {
    method: HttpMethod.POST,
    data: { enabled } satisfies LocalApiSwitchRequestType,
  });
};

// ! The text that asks the server for the whole snapshot (`push.rs`).
const SNAPSHOT_ASKED = "SNAPSHOT";
// ! The text that tells the server this page understands `SNAPSHOT_PATCH` messages (`push.rs`).
const PATCHES_UNDERSTOOD = "SNAPSHOT_PATCH";

const isServerMessage = (value: unknown): value is ServerMessageType =>
  typeof value === "object" &&
  value !== null &&
  "type" in value &&
  ((value.type === ServerMessageKind.SNAPSHOT && "snapshot" in value) ||
    (value.type === ServerMessageKind.SNAPSHOT_PATCH && "patch" in value) ||
    (value.type === ServerMessageKind.EVENT && "event" in value) ||
    (value.type === ServerMessageKind.NOTICE && "notice" in value) ||
    PLATFORM_SERVER_MESSAGES.some(({ kind, field }) => value.type === kind && field in value));

const parseServerMessage = (raw: unknown): ServerMessageType | null => {
  try {
    const value: unknown = JSON.parse(String(raw));

    return isServerMessage(value) ? value : null;
  } catch (e: unknown) {
    console.warn("dropped a malformed dashboard frame", e);

    return null;
  }
};

const subscribeDesktop = async (listeners: ListenersType): Promise<UnsubscribeType> => {
  const ask = (): void => void invoke(TauriCommand.RESEND_SNAPSHOT);
  const pushed = new PatchedSnapshot(ask);
  const stopSnapshot = await listen(DesktopEvent.SNAPSHOT, ({ snapshot, number }) =>
    listeners.onSnapshot(pushed.whole(snapshot, number)),
  );
  const stopPatch = await listen(DesktopEvent.SNAPSHOT_PATCH, (patch) => {
    const snapshot = pushed.patch(patch);

    if (snapshot) {
      listeners.onSnapshot(snapshot);
    }
  });
  const stopEvent = await listen(DesktopEvent.MINER_EVENT, listeners.onEvent);
  const stopPlatform = await Promise.all(PLATFORM_DESKTOP_LISTENS.map((start) => start(listeners)));

  ask();
  listeners.onConnection(true);

  return () => {
    stopSnapshot();
    stopPatch();
    stopEvent();
    stopPlatform.forEach((stop) => stop());
  };
};

// ! Set while the dashboard's push socket runs: an attempt at once, resolved when it opens or fails.
let reconnectDashboard: (() => Promise<void>) | null = null;

export const reconnectNow = (): Promise<void> => reconnectDashboard?.() ?? Promise.resolve();

const subscribeDashboard = (listeners: ListenersType): UnsubscribeType => {
  let socket: WebSocket | null = null;
  let retry: ReturnType<typeof setTimeout> | null = null;
  let closed = false;
  let delay = RECONNECT_DELAY_MIN_MS;
  let waiting: (() => void)[] = [];

  const settle = (): void => {
    waiting.forEach((resolve) => resolve());
    waiting = [];
  };

  const connect = (): void => {
    const protocol = location.protocol === "https:" ? "wss" : "ws";
    // ! RoutesApi is root-absolute ("/api/events"): prefixed with `basePath`
    // instead, the same way http.ts's request interceptor does for every
    // other API call, so the push channel still reaches the server through
    // a reverse proxy's sub-path or Home Assistant's ingress path.
    const current = new WebSocket(
      `${protocol}://${location.host}${basePath}${RoutesApi.EVENTS.slice(1)}`,
    );

    const pushed = new PatchedSnapshot(() => current.send(SNAPSHOT_ASKED));

    socket = current;
    current.onopen = () => {
      current.send(PATCHES_UNDERSTOOD);
      delay = RECONNECT_DELAY_MIN_MS;
      listeners.onConnection(true);
      settle();
    };
    current.onmessage = (frame) => {
      const message = parseServerMessage(frame.data);
      const own = PLATFORM_SERVER_MESSAGES.find(({ kind }) => kind === message?.type);

      if (message && own) {
        own.handle(message, listeners);
      } else if (message?.type === ServerMessageKind.SNAPSHOT) {
        listeners.onSnapshot(pushed.whole(message.snapshot, message.number));
      } else if (message?.type === ServerMessageKind.SNAPSHOT_PATCH) {
        const snapshot = pushed.patch({
          ...message,
          patch: message.patch as SnapshotPatchType,
        });

        if (snapshot) {
          listeners.onSnapshot(snapshot);
        }
      } else if (message?.type === ServerMessageKind.EVENT) {
        listeners.onEvent(message.event);
      } else if (message?.type === ServerMessageKind.NOTICE) {
        listeners.onNotice(message.notice);
      }
    };
    current.onclose = (event) => {
      if (event.code === SocketClose.SESSION_ENDED) {
        closed = true;
        listeners.onSessionEnded();
      }

      listeners.onConnection(false);
      settle();

      if (closed) {
        return;
      }

      retry = setTimeout(connect, delay);
      delay = Math.min(delay * 2, RECONNECT_DELAY_MAX_MS);
    };
    current.onerror = () => current.close();
  };

  connect();

  reconnectDashboard = () =>
    new Promise((resolve) => {
      if (closed || socket?.readyState === WebSocket.OPEN) {
        resolve();

        return;
      }

      waiting.push(resolve);

      if (socket?.readyState !== WebSocket.CONNECTING) {
        if (retry) {
          clearTimeout(retry);
        }

        delay = RECONNECT_DELAY_MIN_MS;
        connect();
      }
    });

  return () => {
    closed = true;
    reconnectDashboard = null;
    settle();

    if (retry) {
      clearTimeout(retry);
    }

    socket?.close();
  };
};

export const subscribe = async (listeners: ListenersType): Promise<UnsubscribeType> => {
  if (DEMO_MODE) {
    return demoSubscribe(listeners);
  }

  return isTauri() ? subscribeDesktop(listeners) : subscribeDashboard(listeners);
};

export const fetchAppInfo = async (): Promise<AppInfoType> =>
  (await transport(TauriCommand.APP_INFO, {})).app;

export const fetchStartupProblem = async (): Promise<StartupProblemType | null> => {
  if (DEMO_MODE) {
    return demoStartupProblem();
  }

  return isTauri() ? ((await invoke(TauriCommand.STARTUP_PROBLEM)).problem ?? null) : null;
};

export const quitApp = async (): Promise<void> => {
  await invoke(TauriCommand.QUIT);
};

export const fetchAutostart = async (): Promise<boolean> =>
  isTauri() ? (await invoke(TauriCommand.AUTOSTART_STATUS)).enabled : false;

export const setAutostart = async (enabled: boolean): Promise<void> => {
  await invoke(TauriCommand.SET_AUTOSTART, { enabled });
};

export const closeWindow = async (action: CloseAction): Promise<void> => {
  await invoke(TauriCommand.CLOSE_WINDOW, { action });
};

export const onCloseRequested = async (callback: () => void): Promise<UnsubscribeType | null> =>
  isTauri() ? listen(DesktopEvent.CLOSE_REQUESTED, callback) : null;

export const openLogsDirectory = async (): Promise<void> => {
  await invoke(TauriCommand.OPEN_LOGS_DIRECTORY);
};

export const openDataDirectory = async (): Promise<void> => {
  await invoke(TauriCommand.OPEN_DATA_DIRECTORY);
};

const JOURNAL_EXPORT_FILES: Record<JournalExportView, string> = {
  [JournalExportView.EVENTS]: "journal",
  [JournalExportView.TECHNICAL]: "technical-logs",
};

const EXPORT_TYPES: Record<ExportFormat, { extension: string; type: string }> = {
  [ExportFormat.CSV]: { extension: "csv", type: "text/csv;charset=utf-8" },
  [ExportFormat.JSON]: { extension: "json", type: "application/json;charset=utf-8" },
};

// ! The file the Journal builds from what it shows: saved where the user picks on desktop (its
// path back), downloaded in a browser (nothing back).
export const saveJournalFile = async (
  content: string,
  view: JournalExportView,
  format: ExportFormat,
): Promise<string | null> => {
  if (isTauri()) {
    return invoke(TauriCommand.SAVE_JOURNAL_FILE, { view, format, content });
  }

  const { extension, type } = EXPORT_TYPES[format];

  downloadFile(
    content,
    type,
    `${JOURNAL_EXPORT_FILES[view]}-${new Date().toISOString().slice(0, 10)}.${extension}`,
  );

  return null;
};

// ! The accounts' settings file: saved where the user picks on desktop (its path back), downloaded
// under `filename` in a browser (nothing back).
export const saveAccountSettingsFile = async (
  content: string,
  filename: string,
): Promise<string | null> => {
  if (isTauri()) {
    return invoke(TauriCommand.SAVE_ACCOUNT_SETTINGS_FILE, { content });
  }

  downloadFile(content, EXPORT_TYPES[ExportFormat.JSON].type, filename);

  return null;
};

export type ExportPredictionsOutcomeType = {
  predictions: number;
  truncated: boolean;
  // ! Only on desktop, where the command itself names the saved file.
  path?: string;
} | null;

export const exportPredictionsToFile = async (
  query: PredictionExportQueryType,
  filename: string,
): Promise<ExportPredictionsOutcomeType> => {
  if (isTauri()) {
    return invoke(TauriCommand.EXPORT_PREDICTIONS_FILE, { query });
  }

  const response = await fetchPredictionsExport(query);

  downloadFile(response.content, EXPORT_TYPES[query.format].type, filename);

  return { predictions: response.predictions, truncated: response.truncated };
};

export const checkForUpdate = async (): Promise<AvailableUpdateType | null> => {
  if (DEMO_MODE) {
    return null;
  }

  if (isTauri()) {
    return invoke(TauriCommand.CHECK_FOR_UPDATE);
  }

  const response = await http<UpdateCheckResponseType>(RoutesApi.UPDATES_CHECK, {
    method: HttpMethod.POST,
  });

  return response.data.check.available ?? null;
};

export const fetchFoundUpdate = async (): Promise<AvailableUpdateType | null> =>
  invoke(TauriCommand.FOUND_UPDATE);

export const takeFailedUpdate = async (): Promise<FailedUpdateType | null> =>
  invoke(TauriCommand.TAKE_FAILED_UPDATE);

export const onUpdateAvailable = (
  callback: (found: AvailableUpdateType) => void,
): Promise<UnsubscribeType> => listenUpdate(UpdateEvent.AVAILABLE, callback);

export const downloadUpdate = async (): Promise<AvailableUpdateType> =>
  invoke(TauriCommand.DOWNLOAD_UPDATE);

export const applyUpdate = async (version: string): Promise<void> => {
  await invoke(TauriCommand.APPLY_UPDATE, { version });
};

export const onUpdateProgress = (
  callback: (progress: UpdateProgressType) => void,
): Promise<UnsubscribeType> => listenUpdate(UpdateEvent.PROGRESS, callback);

// ! The desktop path already enforces https (`open_url.rs`); the web
// dashboard has no such gate on `window.open`, so it checks here instead,
// at the same point a campaign link or an update's URL is opened.
const isHttpsUrl = (url: string): boolean => {
  try {
    return new URL(url).protocol === "https:";
  } catch (e: unknown) {
    return false;
  }
};

export const openUrl = async (url: string): Promise<void> => {
  if (isTauri()) {
    await invoke(TauriCommand.OPEN_URL, { url });

    return;
  }

  if (isHttpsUrl(url)) {
    window.open(url, "_blank", "noopener,noreferrer");
  }
};

// ! The backend resolves the actual URL from the account's own campaigns first, then its
// catalogue; `url` is only used for the non-Tauri (browser) fallback, which has neither.
export const openCampaignLink = async (
  accountId: string,
  campaignId: string,
  url: string,
): Promise<string> => {
  if (isTauri()) {
    return await invoke(TauriCommand.OPEN_CAMPAIGN_LINK, { accountId, campaignId });
  }

  if (!isHttpsUrl(url)) {
    return "";
  }

  window.open(url, "_blank", "noopener,noreferrer");

  return new URL(url).host;
};

export const fetchAuthStatus = async (): Promise<AuthStatusType> => {
  if (DEMO_MODE) {
    return demoAuthStatus();
  }

  if (isTauri()) {
    return {
      authorized: true,
      public: false,
      via_header: false,
      header_user: null,
      header_name: null,
      ingress_trust: false,
      permissions: [LocalApiPermission.ADMIN],
    };
  }

  const response = await http<AuthResponseType>(RoutesApi.AUTH, { method: HttpMethod.GET });

  return response.data.auth;
};

export const signIn = async (password: string): Promise<void> => {
  if (DEMO_MODE) {
    return;
  }

  await http<null>(RoutesApi.AUTH, {
    method: HttpMethod.POST,
    data: { password } satisfies DashboardLoginRequestType,
  });
};

export const signOut = async (): Promise<void> => {
  if (!DEMO_MODE) {
    await http<null>(RoutesApi.AUTH, { method: HttpMethod.DELETE });
  }
};

export const reportActivity = async (): Promise<void> => {
  if (!DEMO_MODE) {
    await http<null>(RoutesApi.ACTIVITY, { method: HttpMethod.POST });
  }
};
