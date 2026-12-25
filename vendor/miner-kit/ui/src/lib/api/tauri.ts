// ! Command names are kept by hand in TauriCommand: a renamed `#[tauri::command]` fails only at run time.

import type { ExportFormat } from "../bindings/ExportFormat";
import type { JournalExportView } from "../journal/journal.constants";
import { invoke as tauriInvoke } from "@tauri-apps/api/core";
import { listen as tauriListen } from "@tauri-apps/api/event";

import type { AvailableUpdateType } from "../bindings/AvailableUpdateType";
import type { SearchResponseType } from "../bindings/SearchResponseType";
import type { DesktopEvent } from "../bindings/DesktopEvent";
import type { AppInfoResponseType } from "../bindings/AppInfoResponseType";
import type { AutostartResponseType } from "../bindings/AutostartResponseType";
import type { ChannelResponseType } from "../bindings/ChannelResponseType";
import type { ChannelsLookupResponseType } from "../bindings/ChannelsLookupResponseType";
import type { CloseAction } from "../bindings/CloseAction";
import type { CommandType } from "../bindings/CommandType";
import type { FollowsResponseType } from "../bindings/FollowsResponseType";
import type { HistoryPredictionsQueryType } from "../bindings/HistoryPredictionsQueryType";
import type { HistoryPredictionsResponseType } from "../bindings/HistoryPredictionsResponseType";
import type { HistoryQueryType } from "../bindings/HistoryQueryType";
import type { HistoryResponseType } from "../bindings/HistoryResponseType";
import type { HistoryStatsQueryType } from "../bindings/HistoryStatsQueryType";
import type { HistoryStatsResponseType } from "../bindings/HistoryStatsResponseType";
import type { HistoryCurveQueryType } from "../bindings/HistoryCurveQueryType";
import type { HistoryCurveResponseType } from "../bindings/HistoryCurveResponseType";
import type { AccountSettingsPatchType } from "../bindings/AccountSettingsPatchType";
import type { CheckPastedTokenResponseType } from "../bindings/CheckPastedTokenResponseType";
import type { ImportTokensResponseType } from "../bindings/ImportTokensResponseType";
import type { LogsQueryType } from "../bindings/LogsQueryType";
import type { CatalogResponseType } from "../bindings/CatalogResponseType";
import type { LogsResponseType } from "../bindings/LogsResponseType";
import type { MinerEventType } from "../bindings/MinerEventType";
import type { NotificationPreviewResponseType } from "../bindings/NotificationPreviewResponseType";
import type { NotificationPreviewRequestType } from "../bindings/NotificationPreviewRequestType";
import type { NotificationTestRequestType } from "../bindings/NotificationTestRequestType";
import type { NotificationTestType } from "../bindings/NotificationTestType";
import type { PredictionExportQueryType } from "../bindings/PredictionExportQueryType";
import type { PredictionExportResponseType } from "../bindings/PredictionExportResponseType";
import type { ProxyTestResponseType } from "../bindings/ProxyTestResponseType";
import type { ProxyTestTarget } from "../bindings/ProxyTestTarget";
import type { RequestsQueryType } from "../bindings/RequestsQueryType";
import type { RequestsResponseType } from "../bindings/RequestsResponseType";
import type { LocalApiTokensResponseType } from "../bindings/LocalApiTokensResponseType";
import type { CreateLocalApiTokenRequestType } from "../bindings/CreateLocalApiTokenRequestType";
import type { CreateLocalApiTokenResponseType } from "../bindings/CreateLocalApiTokenResponseType";
import type { WebhooksResponseType } from "../bindings/WebhooksResponseType";
import type { CreateWebhookRequestType } from "../bindings/CreateWebhookRequestType";
import type { CreateWebhookResponseType } from "../bindings/CreateWebhookResponseType";
import type { AccountSignInResponseType } from "../bindings/AccountSignInResponseType";
import type { UpdateWebhookRequestType } from "../bindings/UpdateWebhookRequestType";
import type { RegenerateWebhookSecretResponseType } from "../bindings/RegenerateWebhookSecretResponseType";
import type { WebhookDeliveryType } from "../bindings/WebhookDeliveryType";
import type { WebhookDeliveriesResponseType } from "../bindings/WebhookDeliveriesResponseType";
import type { RemoteAccessStatusType } from "../bindings/RemoteAccessStatusType";
import type { RemoteAccessMethod } from "../bindings/RemoteAccessMethod";
import type { LocalApiReach } from "../bindings/LocalApiReach";
import type { LocalApiServerStatusType } from "../bindings/LocalApiServerStatusType";
import type { SnapshotResponseType } from "../bindings/SnapshotResponseType";
import type { SnapshotType } from "../bindings/SnapshotType";
import type { SnapshotPatchMessageType } from "../state/snapshot-patch";
import type { StartupProblemResponseType } from "../bindings/StartupProblemResponseType";
import type { ViewStateType } from "../bindings/ViewStateType";
import type { ViewStateUpdateType } from "../bindings/ViewStateUpdateType";
import { toApiError } from "../errors/errors.utils";
import type { TauriCommand, UpdateEvent } from "./api.constants";
import type { PlatformDesktopEventsType, PlatformTauriCommandsType } from "../../platform/api";

export type UnsubscribeType = () => void;

// ! Hand mirrors of `FailedUpdateDto`, `UpdateProgressDto` (src-tauri/src/updates.rs): no bindings there.
export type FailedUpdateType = { version: string };

export type UpdateProgressType = {
  downloaded: number;
  total: number | null;
};

// ! Hand mirror of `commands::ExportPredictionsResult` (src-tauri/src/commands.rs): no binding there.
export type ExportPredictionsResultType = {
  path: string;
  predictions: number;
  truncated: boolean;
};

// ! The kit's commands, then the app's own (`platform/api.ts`).
export type TauriCommandsType = PlatformTauriCommandsType & {
  [TauriCommand.SNAPSHOT]: { args: undefined; result: SnapshotResponseType };
  [TauriCommand.COMMAND]: { args: { command: CommandType }; result: null };
  [TauriCommand.START_ACCOUNT_SIGN_IN]: {
    args: undefined;
    result: AccountSignInResponseType;
  };
  [TauriCommand.CHECK_PASTED_TOKEN]: {
    args: { token: string };
    result: CheckPastedTokenResponseType;
  };
  [TauriCommand.IMPORT_TOKENS]: {
    args: { tokens: string[]; settings: AccountSettingsPatchType; applyExistingSettings: boolean };
    result: ImportTokensResponseType;
  };
  [TauriCommand.LOOKUP_CHANNEL]: { args: { login: string }; result: ChannelResponseType };
  [TauriCommand.LOOKUP_CHANNELS]: {
    args: { logins: string[] };
    result: ChannelsLookupResponseType;
  };
  [TauriCommand.SEARCH]: { args: { query: string }; result: SearchResponseType };
  [TauriCommand.FOLLOWS]: { args: { accountId: string }; result: FollowsResponseType };
  [TauriCommand.TEST_NOTIFICATION]: {
    args: { request: NotificationTestRequestType };
    result: NotificationTestType;
  };
  [TauriCommand.PREVIEW_NOTIFICATIONS]: {
    args: { request: NotificationPreviewRequestType };
    result: NotificationPreviewResponseType;
  };
  [TauriCommand.TEST_PROXY]: {
    args: { url: string; target: ProxyTestTarget };
    result: ProxyTestResponseType;
  };
  [TauriCommand.HISTORY]: { args: { query: HistoryQueryType }; result: HistoryResponseType };
  [TauriCommand.HISTORY_PREDICTIONS]: {
    args: { query: HistoryPredictionsQueryType };
    result: HistoryPredictionsResponseType;
  };
  [TauriCommand.HISTORY_STATS]: {
    args: { query: HistoryStatsQueryType };
    result: HistoryStatsResponseType;
  };
  [TauriCommand.HISTORY_CURVE]: {
    args: { query: HistoryCurveQueryType };
    result: HistoryCurveResponseType;
  };
  [TauriCommand.PREDICTIONS_EXPORT]: {
    args: { query: PredictionExportQueryType };
    result: PredictionExportResponseType;
  };
  [TauriCommand.CATALOG]: { args: undefined; result: CatalogResponseType };
  [TauriCommand.LOGS]: { args: { query: LogsQueryType }; result: LogsResponseType };
  [TauriCommand.REQUESTS]: { args: { query: RequestsQueryType }; result: RequestsResponseType };
  [TauriCommand.LOCAL_API_TOKENS]: { args: undefined; result: LocalApiTokensResponseType };
  [TauriCommand.CREATE_LOCAL_API_TOKEN]: {
    args: { request: CreateLocalApiTokenRequestType };
    result: CreateLocalApiTokenResponseType;
  };
  [TauriCommand.REVOKE_LOCAL_API_TOKEN]: { args: { id: string }; result: null };
  [TauriCommand.LOCAL_API_WEBHOOKS]: { args: undefined; result: WebhooksResponseType };
  [TauriCommand.CREATE_WEBHOOK]: {
    args: { request: CreateWebhookRequestType };
    result: CreateWebhookResponseType;
  };
  [TauriCommand.UPDATE_WEBHOOK]: { args: { request: UpdateWebhookRequestType }; result: null };
  [TauriCommand.DELETE_WEBHOOK]: { args: { id: string }; result: null };
  [TauriCommand.REGENERATE_WEBHOOK_SECRET]: {
    args: { id: string };
    result: RegenerateWebhookSecretResponseType;
  };
  [TauriCommand.TEST_WEBHOOK]: { args: { id: string }; result: WebhookDeliveryType };
  [TauriCommand.WEBHOOK_DELIVERIES]: {
    args: { id: string };
    result: WebhookDeliveriesResponseType;
  };
  [TauriCommand.REMOTE_ACCESS_STATUS]: { args: undefined; result: RemoteAccessStatusType };
  [TauriCommand.REMOTE_ACCESS_START]: {
    args: { method: RemoteAccessMethod; password: string };
    result: RemoteAccessStatusType;
  };
  [TauriCommand.REMOTE_ACCESS_STOP]: { args: undefined; result: RemoteAccessStatusType };
  [TauriCommand.LOCAL_API_SERVER_STATUS]: { args: undefined; result: LocalApiServerStatusType };
  [TauriCommand.LOCAL_API_SERVER_START]: {
    args: { port: number; reach: LocalApiReach };
    result: LocalApiServerStatusType;
  };
  [TauriCommand.LOCAL_API_SERVER_STOP]: { args: undefined; result: LocalApiServerStatusType };
  [TauriCommand.CLOSE_WINDOW]: { args: { action: CloseAction }; result: null };
  [TauriCommand.SET_WINDOW_SHOWN]: { args: { shown: boolean }; result: null };
  [TauriCommand.RESEND_SNAPSHOT]: { args: undefined; result: null };
  [TauriCommand.APP_INFO]: { args: undefined; result: AppInfoResponseType };
  [TauriCommand.STARTUP_PROBLEM]: { args: undefined; result: StartupProblemResponseType };
  [TauriCommand.QUIT]: { args: undefined; result: null };
  [TauriCommand.OPEN_LOGS_DIRECTORY]: { args: undefined; result: null };
  [TauriCommand.AUTOSTART_STATUS]: { args: undefined; result: AutostartResponseType };
  [TauriCommand.SET_AUTOSTART]: { args: { enabled: boolean }; result: null };
  [TauriCommand.OPEN_DATA_DIRECTORY]: { args: undefined; result: null };
  [TauriCommand.SAVE_JOURNAL_FILE]: {
    args: { view: JournalExportView; format: ExportFormat; content: string };
    result: string | null;
  };
  [TauriCommand.SAVE_ACCOUNT_SETTINGS_FILE]: { args: { content: string }; result: string | null };
  [TauriCommand.EXPORT_PREDICTIONS_FILE]: {
    args: { query: PredictionExportQueryType };
    result: ExportPredictionsResultType | null;
  };
  [TauriCommand.CHECK_FOR_UPDATE]: { args: undefined; result: AvailableUpdateType | null };
  [TauriCommand.FOUND_UPDATE]: { args: undefined; result: AvailableUpdateType | null };
  [TauriCommand.TAKE_FAILED_UPDATE]: { args: undefined; result: FailedUpdateType | null };
  [TauriCommand.DOWNLOAD_UPDATE]: { args: undefined; result: AvailableUpdateType };
  [TauriCommand.APPLY_UPDATE]: { args: { version: string }; result: null };
  [TauriCommand.OPEN_URL]: { args: { url: string }; result: null };
  [TauriCommand.OPEN_CAMPAIGN_LINK]: {
    args: { accountId: string; campaignId: string };
    result: string;
  };
  [TauriCommand.VIEW_STATE]: { args: undefined; result: ViewStateType };
  [TauriCommand.UPDATE_VIEW_STATE]: { args: { update: ViewStateUpdateType }; result: null };
};

export type ArgumentsType<K extends TauriCommand> = TauriCommandsType[K]["args"] extends undefined
  ? []
  : [TauriCommandsType[K]["args"]];

type DesktopEventsType = PlatformDesktopEventsType & {
  [DesktopEvent.SNAPSHOT]: { number: number; snapshot: SnapshotType };
  [DesktopEvent.SNAPSHOT_PATCH]: SnapshotPatchMessageType;
  [DesktopEvent.MINER_EVENT]: MinerEventType;
  [DesktopEvent.CLOSE_REQUESTED]: null;
};

type UpdateEventsType = {
  [UpdateEvent.PROGRESS]: UpdateProgressType;
  [UpdateEvent.AVAILABLE]: AvailableUpdateType;
};

export const isTauri = (): boolean => "__TAURI_INTERNALS__" in window;

// ! Through the bundled API module, never `window`: a script injected into the page cannot reach `invoke`.
export const invoke = async <K extends TauriCommand>(
  command: K,
  ...args: ArgumentsType<K>
): Promise<TauriCommandsType[K]["result"]> => {
  try {
    return await tauriInvoke<TauriCommandsType[K]["result"]>(command, args[0]);
  } catch (e: unknown) {
    throw toApiError(e);
  }
};

export const listen = <K extends DesktopEvent>(
  event: K,
  handler: (payload: DesktopEventsType[K]) => void,
): Promise<UnsubscribeType> =>
  tauriListen<DesktopEventsType[K]>(event, (message) => handler(message.payload));

export const listenUpdate = <K extends UpdateEvent>(
  event: K,
  handler: (payload: UpdateEventsType[K]) => void,
): Promise<UnsubscribeType> =>
  tauriListen<UpdateEventsType[K]>(event, (message) => handler(message.payload));
