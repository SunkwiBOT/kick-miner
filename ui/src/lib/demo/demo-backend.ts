// ! The demo's fake server: holds an in-memory snapshot, answers every call the UI makes through
// `api/client.ts`, and ticks minutes/points/XP on its own so the interface feels alive.
// Dynamically imported only when `DEMO_MODE` is true (`demo.constants.ts`): never bundled in the
// real app.
import { DEMO_FOLLOWED_CHANNELS } from "./demo-follow-sync";
import { LocalApiPermission } from "../bindings/LocalApiPermission";
import { PasswordOrigin } from "../bindings/PasswordOrigin";
import { AccountStatus } from "../bindings/AccountStatus";
import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { ExportAccountsRequestType } from "../bindings/ExportAccountsRequestType";
import type { ImportAccountsRequestType } from "../bindings/ImportAccountsRequestType";
import type { ImportTokenOutcomeType } from "../bindings/ImportTokenOutcomeType";
import type { OpenAccountsFileRequestType } from "../bindings/OpenAccountsFileRequestType";
import { demoExportAccounts, demoOpenAccounts, demoSignIns } from "./demo-accounts-file";
import type { AuthStatusType } from "../bindings/AuthStatusType";
import type { ChannelType } from "../bindings/ChannelType";
import type { ChannelsLookupResponseType } from "../bindings/ChannelsLookupResponseType";
import type { CheckPastedTokenRequestType } from "../bindings/CheckPastedTokenRequestType";
import type { CommandType } from "../bindings/CommandType";
import { EventCategory } from "../bindings/EventCategory";
import { EventKind } from "../bindings/EventKind";
import { ImportTokensFlowStatus } from "../bindings/ImportTokensFlowStatus";
import type { ImportTokensRequestType } from "../bindings/ImportTokensRequestType";
import { AccountSignInStatus } from "../bindings/AccountSignInStatus";
import type { LocalApiTokenViewType } from "../bindings/LocalApiTokenViewType";
import type { CreateLocalApiTokenRequestType } from "../bindings/CreateLocalApiTokenRequestType";
import type { HistoryCurveQueryType } from "../bindings/HistoryCurveQueryType";
import type { BetsExportQueryType } from "../bindings/BetsExportQueryType";
import type { StrategyHistoryQueryType } from "../bindings/StrategyHistoryQueryType";
import type { HistoryPredictionsQueryType } from "../bindings/HistoryPredictionsQueryType";
import type { HistoryStatsQueryType } from "../bindings/HistoryStatsQueryType";
import type { HistoryStatsResponseType } from "../bindings/HistoryStatsResponseType";
import type { MinerEventType } from "../bindings/MinerEventType";
import type { WebhookDeliveryType } from "../bindings/WebhookDeliveryType";
import { WebhookDeliveryOutcome } from "../bindings/WebhookDeliveryOutcome";
import type { WebhookIdRequestType } from "../bindings/WebhookIdRequestType";
import type { PointsByDayType } from "../bindings/PointsByDayType";
import type { NotificationTestRequestType } from "../bindings/NotificationTestRequestType";
import type { NotificationTestType } from "../bindings/NotificationTestType";
import type { SummaryPreviewRequestType } from "../bindings/SummaryPreviewRequestType";
import type { SummaryTestRequestType } from "../bindings/SummaryTestRequestType";
import { NotificationTarget } from "../bindings/NotificationTarget";
import type { NotificationPreviewRequestType } from "../bindings/NotificationPreviewRequestType";
import { TauriCommand } from "../api/api.constants";
import { demoAppInfo } from "./demo-app-info";
import { demoLogsPage, demoRequestsPage } from "./demo-technical";
import { LogLevel } from "../bindings/LogLevel";
import type { LogsQueryType } from "../bindings/LogsQueryType";
import type { LogsResponseType } from "../bindings/LogsResponseType";
import type { RequestEntryType } from "../bindings/RequestEntryType";
import { RequestKind } from "../bindings/RequestKind";
import { RequestOutcome } from "../bindings/RequestOutcome";
import { RequestSource } from "../bindings/RequestSource";
import type { RequestsQueryType } from "../bindings/RequestsQueryType";
import type { RequestsResponseType } from "../bindings/RequestsResponseType";
import { SocketEvent } from "../bindings/SocketEvent";
import type { SearchQueryType } from "../bindings/SearchQueryType";
import type { SearchResponseType } from "../bindings/SearchResponseType";
import type { ViewStateType } from "../bindings/ViewStateType";
import type { WebhookViewType } from "../bindings/WebhookViewType";
import type { CreateWebhookRequestType } from "../bindings/CreateWebhookRequestType";
import { BetResult } from "../bindings/BetResult";
import { ExportFormat } from "../bindings/ExportFormat";
import type { PredictionExportQueryType } from "../bindings/PredictionExportQueryType";
import type { PredictionExportResponseType } from "../bindings/PredictionExportResponseType";
import { demoBetsExport, demoStrategyHistory } from "./demo-betting";
import { demoHistoryPredictions, demoPredictions, demoPredictionsCsv } from "./demo-predictions";
import { DEMO_LIVE_REFRESH_MS, DEMO_TICK_MS } from "./demo.constants";
import {
  DEMO_REAL_CHANNELS,
  defaultAccountSettings,
  demoNewStreamer,
  realChannelType,
} from "./demo-fixtures";
import { REAL_BALANCE, newAccount, realChannel } from "./demo-accounts";
import { handleCommand, randomKey } from "./demo-commands";
import { seedHistory, watchMinutesByStreamer } from "./demo-journal";
import { demoPreviews, demoSummary } from "./demo-previews";
import { demoAvatar } from "./demo-avatar";
import { buildSnapshot, emit, farmedCampaign, firstUnclaimedDrop, push } from "./demo-snapshot";
import { type ListenersType, demo, iso, now } from "./demo-state";
import { loadLiveData, tick } from "./demo-ticks";
import {
  scenarioCatalogue,
  scenarioConnected,
  scenarioPassword,
  scenarioStartupProblem,
  startScenario,
} from "./demo-scenarios";

// ! The demo's own webhook tests, newest first, as the server keeps them.
const demoDeliveries = new Map<string, WebhookDeliveryType[]>();

export const demoSubscribe = (l: ListenersType): (() => void) => {
  demo.listeners = l;
  demo.listeners.onConnection(scenarioConnected());
  push();

  demo.tickHandle = setInterval(tick, DEMO_TICK_MS);
  demo.liveHandle = setInterval(() => void loadLiveData(), DEMO_LIVE_REFRESH_MS);
  void loadLiveData();

  return () => {
    clearInterval(demo.tickHandle);
    clearInterval(demo.liveHandle);

    demo.listeners = null;
  };
};

// ! The banner's « Simulate… » menu calls these directly (never through `demoTransport`'s
// `CommandType`: no such command exists in the real core, these are demo-only shortcuts): each
// puts the real app into the exact state a live account would reach on its own.
export const simulateDropFinish = (): void => {
  const account = demo.accounts.find((candidate) => candidate.status === AccountStatus.MINING);
  const current = account ? firstUnclaimedDrop(account) : null;

  if (!account || !current) {
    return;
  }

  current.drop.current_minutes = current.drop.required_minutes;
  current.drop.claimed = true;
  current.drop.instance_id = `demo-instance-${current.drop.id}`;
  account.dropsClaimed += 1;
  emit(account, EventKind.DROP_CLAIMED, EventCategory.DROPS, current.drop.name, {
    campaign_id: current.campaign.id,
    campaign_name: current.campaign.name,
    drop_id: current.drop.id,
  });
  push();
};

const SIMULATED_STREAM_LOGIN = "n3on";

export const simulateStreamStart = (): void => {
  const account = demo.accounts.find((candidate) => candidate.status === AccountStatus.MINING);

  if (!account) {
    return;
  }

  account.settings = {
    ...account.settings,
    channel_points: {
      ...account.settings.channel_points,
      streamers: [
        ...account.settings.channel_points.streamers,
        { ...demoNewStreamer, login: SIMULATED_STREAM_LOGIN },
      ],
    },
  };
  account.pointsBalance[SIMULATED_STREAM_LOGIN] = REAL_BALANCE[SIMULATED_STREAM_LOGIN] ?? 0;

  const channel = realChannelType(realChannel(SIMULATED_STREAM_LOGIN), { live: true });

  emit(account, EventKind.STREAM_ONLINE, EventCategory.OTHER, channel.display_name, {
    channel: channel.login,
    channel_name: channel.display_name,
    avatar: channel.avatar_url,
  });
  push();
};

// ! The app's own offline indicator, then its recovery, a few seconds later.
export const simulatePlatformOutage = (): void => {
  clearTimeout(demo.outageTimer);
  demo.listeners?.onConnection(false);
  demo.outageTimer = setTimeout(() => demo.listeners?.onConnection(true), 4_000);
};

const channelBook = (): Map<string, ChannelType> => {
  const book = new Map<string, ChannelType>();

  for (const channel of DEMO_FOLLOWED_CHANNELS) {
    book.set(channel.login, channel);
  }

  for (const real of DEMO_REAL_CHANNELS) {
    book.set(real.login, realChannelType(real, { live: true }));
  }

  for (const campaign of demo.catalogCampaigns) {
    for (const channel of campaign.live_channels) {
      book.set(channel.login, channel);
    }
  }

  return book;
};

const inRange = (event: MinerEventType, sinceMs: number, untilMs: number): boolean => {
  const at = new Date(event.at).getTime();

  return at >= sinceMs && at <= untilMs;
};

export const demoTransport = async (
  command: TauriCommand,
  request: { params?: object; data?: unknown },
): Promise<unknown> => {
  switch (command) {
    case TauriCommand.APP_INFO:
      return { app: demoAppInfo(buildSnapshot().version) };

    case TauriCommand.SNAPSHOT: {
      return { snapshot: buildSnapshot() };
    }

    case TauriCommand.COMMAND: {
      handleCommand(request.data as CommandType);

      return {};
    }

    case TauriCommand.CHECK_PASTED_TOKEN: {
      const { token } = request.data as CheckPastedTokenRequestType;

      const login = `pasted-${token.slice(0, 4).toLowerCase()}`;

      return {
        check: {
          login,
          display_name: "Pasted account",
          avatar_url: demoAvatar(login),
          already_added: false,
        },
      };
    }

    case TauriCommand.EXPORT_ACCOUNTS:
      return demoExportAccounts(
        request.data as ExportAccountsRequestType,
        buildSnapshot().accounts,
      );

    case TauriCommand.OPEN_ACCOUNTS_FILE:
      return demoOpenAccounts(
        request.data as OpenAccountsFileRequestType,
        defaultAccountSettings({}),
      );

    case TauriCommand.IMPORT_ACCOUNTS: {
      const body = request.data as ImportAccountsRequestType<AccountSettingsType>;
      const signIns = demoSignIns(body.content);
      const lines = body.accounts.map(({ id, settings }): ImportTokenOutcomeType => {
        const found = signIns.find((signIn) => signIn.id === id);

        if (found && !demo.accounts.some((account) => account.id === id)) {
          const added = newAccount(AccountStatus.PAUSED);

          demo.accounts.push({
            ...added,
            id,
            login: found.login,
            displayName: found.display_name,
            avatarUrl: found.avatar_url ?? added.avatarUrl,
            nickname: found.nickname,
            settings: { ...added.settings, ...settings, enabled: false },
          });

          return { status: "IMPORTED", account_id: id, refreshed: false };
        }

        return { status: "IMPORTED", account_id: id, refreshed: true };
      });

      demo.pendingImport = {
        flow_id: "demo-import-file",
        lines,
        status: ImportTokensFlowStatus.COMPLETED,
      };
      push();

      return { import: demo.pendingImport };
    }

    case TauriCommand.IMPORT_TOKENS: {
      const { tokens, settings } = request.data as ImportTokensRequestType;
      const added = tokens.map(() => {
        const account = newAccount(AccountStatus.STARTING, {});

        account.settings = { ...account.settings, proxy: settings.proxy };
        demo.accounts.push(account);

        return account;
      });

      demo.pendingImport = {
        flow_id: "demo-import",
        status: ImportTokensFlowStatus.COMPLETED,
        lines: added.map((account) => ({
          status: "IMPORTED",
          account_id: account.id,
          refreshed: false,
        })),
      };
      push();

      return { import: demo.pendingImport };
    }

    case TauriCommand.START_ACCOUNT_SIGN_IN: {
      return {
        sign_in: {
          status: AccountSignInStatus.WAITING,
          user_code: "DEMO-CODE",
          verification_uri: "https://kick-alerts.com/activate",
          expires_at: iso(now() + 10 * 60_000),
        },
      };
    }

    case TauriCommand.LOOKUP_CHANNEL: {
      const { login } = request.params as { login: string };
      const book = channelBook();

      return { channel: book.get(login) ?? { id: login, login, display_name: login, live: false } };
    }

    case TauriCommand.SEARCH: {
      const { query } = request.params as SearchQueryType;
      const needle = query.toLowerCase();

      const categories = demo.catalogCampaigns
        .map((campaign) => campaign.category)
        .filter((category) => category.name.toLowerCase().includes(needle))
        .map((category) => ({
          id: category.id,
          name: category.name,
          slug: category.slug,
          box_art_url: category.box_art_url,
        }));

      const channels = [...channelBook().values()]
        .filter(
          (channel) =>
            channel.login.includes(needle) || channel.display_name.toLowerCase().includes(needle),
        )
        .map((channel) => ({
          id: channel.id,
          login: channel.login,
          display_name: channel.display_name,
          avatar_url: channel.avatar_url,
          live: channel.live,
        }));

      return { categories, channels } satisfies SearchResponseType;
    }

    case TauriCommand.LOOKUP_CHANNELS: {
      const { logins } = request.data as { logins: string[] };
      const book = channelBook();
      const channels = logins
        .map((login) => book.get(login))
        .filter((channel): channel is ChannelType => channel !== undefined);
      const missing = logins.filter((login) => !book.has(login));

      return { channels, missing, unchecked: [] } satisfies ChannelsLookupResponseType;
    }

    case TauriCommand.FOLLOWS: {
      const { account_id } = request.params as { account_id: string };
      const account = demo.accounts.find((candidate) => candidate.id === account_id);
      const logins = account ? Object.keys(account.pointsBalance) : [];

      return {
        channels: logins.map((login) => realChannelType(realChannel(login), { live: true })),
      };
    }

    case TauriCommand.TEST_NOTIFICATION: {
      const { target } = request.data as NotificationTestRequestType;

      return { target: NotificationTarget[target] } satisfies NotificationTestType;
    }

    case TauriCommand.PREVIEW_NOTIFICATIONS:
      return { previews: await demoPreviews(request.data as NotificationPreviewRequestType) };

    case TauriCommand.PREVIEW_SUMMARY:
      return await demoSummary(request.data as SummaryPreviewRequestType);

    case TauriCommand.TEST_SUMMARY:
      return {
        target: NotificationTarget[(request.data as SummaryTestRequestType).target.target],
        problem: undefined,
      } satisfies NotificationTestType;

    case TauriCommand.TEST_PROXY: {
      return { latency_ms: 42 };
    }

    case TauriCommand.HISTORY: {
      const query = (request.params ?? {}) as {
        account_ids?: string[];
        category?: EventCategory;
        kinds?: EventKind[];
        before_id?: number;
        limit?: number;
      };
      let events = [...demo.journal].reverse();

      if (query.account_ids?.length) {
        events = events.filter((event) => query.account_ids?.includes(event.account_id));
      }

      if (query.category) {
        events = events.filter((event) => event.category === query.category);
      }

      if (query.kinds?.length) {
        events = events.filter((event) => query.kinds?.includes(event.kind));
      }

      if (query.before_id) {
        events = events.filter((event) => event.id < (query.before_id ?? Infinity));
      }

      const limit = query.limit ?? 100;
      const page = events.slice(0, limit);

      return { events: page, next_before_id: page.length === limit ? page.at(-1)?.id : undefined };
    }

    case TauriCommand.STRATEGY_HISTORY:
      return demoStrategyHistory(request.params as StrategyHistoryQueryType);

    case TauriCommand.BETS_EXPORT:
      return demoBetsExport(request.params as BetsExportQueryType);

    case TauriCommand.HISTORY_PREDICTIONS:
      return demoHistoryPredictions(request.params as HistoryPredictionsQueryType);

    case TauriCommand.HISTORY_STATS: {
      const query = request.params as HistoryStatsQueryType;
      const sinceMs = new Date(query.since).getTime();
      const untilMs = new Date(query.until).getTime();
      const scoped = demo.journal.filter(
        (event) =>
          inRange(event, sinceMs, untilMs) &&
          (!query.account_ids || query.account_ids.includes(event.account_id)),
      );
      const pointsEvents = scoped.filter((event) => event.kind === EventKind.POINTS_EARNED);
      const claims = scoped.filter((event) => event.kind === EventKind.DROP_CLAIMED);
      const predictionsWon = scoped.filter(
        (event) =>
          event.kind === EventKind.PREDICTION_RESULT && event.context.bet_result === BetResult.WIN,
      );

      // ! Bucketed on the caller's own day boundaries, like the core: one row per day and reason.
      const boundaries = [...query.day_boundaries].sort((a, b) => Date.parse(a) - Date.parse(b));
      const byDay = new Map<string, { row: PointsByDayType; channels: Map<string, number> }>();
      const byStreamer = new Map<string, number>();
      const predictionsWonByStreamer = new Map<string, number>();

      for (const event of predictionsWon) {
        if (event.context.channel) {
          predictionsWonByStreamer.set(
            event.context.channel,
            (predictionsWonByStreamer.get(event.context.channel) ?? 0) + 1,
          );
        }
      }

      for (const event of pointsEvents) {
        const earned = event.context.earned ?? 0;
        const channel = event.context.channel;
        const dayStart = boundaries.findLast(
          (boundary) => Date.parse(boundary) <= Date.parse(event.at),
        );

        if (channel) {
          byStreamer.set(channel, (byStreamer.get(channel) ?? 0) + earned);
        }

        if (!dayStart) {
          continue;
        }

        const reason = event.context.reason ?? "";
        const key = `${dayStart} ${reason}`;
        const day = byDay.get(key) ?? {
          row: { day_start: dayStart, reason, points: 0, channels: [], channel_count: 0 },
          channels: new Map<string, number>(),
        };

        day.row.points += earned;

        if (channel) {
          day.channels.set(channel, (day.channels.get(channel) ?? 0) + earned);
        }

        byDay.set(key, day);
      }

      const byCategory = new Map<string, number>();

      for (const event of claims) {
        const category = event.context.category ?? "";

        byCategory.set(category, (byCategory.get(category) ?? 0) + 1);
      }

      const topStreamers = [...byStreamer.entries()]
        .sort(([, a], [, b]) => b - a)
        .map(([login, points]) => ({ login, points }));
      const dropsByCategory = [...byCategory.entries()]
        .sort(([, a], [, b]) => b - a)
        .map(([category, count]) => ({ category: category || undefined, count }));
      const watched = [
        ...watchMinutesByStreamer(
          demo.journal.filter(
            (event) => !query.account_ids || query.account_ids.includes(event.account_id),
          ),
          sinceMs,
          untilMs,
        ).entries(),
      ]
        .sort(([, a], [, b]) => b - a)
        .map(([login, minutes]) => ({ login, minutes }));

      return {
        points_by_day: [...byDay.values()].map(({ row, channels }) => {
          const top = [...channels.entries()]
            .sort(([, a], [, b]) => b - a)
            .map(([login, points]) => ({ login, points }));

          return { ...row, channels: top, channel_count: top.length };
        }),
        drops_by_category: dropsByCategory,
        top_streamers_by_points: topStreamers,
        points_total: pointsEvents.reduce((sum, event) => sum + (event.context.earned ?? 0), 0),
        drops_claimed_total: claims.length,
        // ! As the core: the period's and accounts' own minutes, the sum its top streamer comes from.
        minutes_watched_total: watched.reduce((sum, row) => sum + row.minutes, 0),
        top_points_streamer: topStreamers.at(0),
        top_category: dropsByCategory.at(0),
        top_watched_streamer: watched.at(0),
        predictions_won_total: predictionsWon.length,
        top_predictions_streamer: [...predictionsWonByStreamer.entries()]
          .sort(([, a], [, b]) => b - a)
          .map(([login, won]) => ({ login, won }))
          .at(0),
      } satisfies HistoryStatsResponseType;
    }

    case TauriCommand.PREDICTIONS_EXPORT: {
      const query = request.params as PredictionExportQueryType;
      const records = demoPredictions(query);

      return {
        content:
          query.format === ExportFormat.JSON
            ? JSON.stringify(records, null, 2)
            : demoPredictionsCsv(records),
        predictions: records.length,
        truncated: false,
      } satisfies PredictionExportResponseType;
    }

    case TauriCommand.HISTORY_CURVE: {
      const query = request.params as HistoryCurveQueryType;
      const sinceMs = new Date(query.since).getTime();
      const untilMs = new Date(query.until).getTime();

      return {
        events: demo.journal.filter(
          (event) =>
            event.account_id === query.account_id &&
            event.context.channel === query.channel &&
            inRange(event, sinceMs, untilMs),
        ),
        since: query.since,
        until: query.until,
      };
    }

    case TauriCommand.CATALOG: {
      return { campaigns: scenarioCatalogue() ? demo.catalogCampaigns : [] };
    }

    case TauriCommand.LOGS: {
      const login = demo.accounts[0]?.login;
      const lines = [
        {
          level: LogLevel.INFO,
          target: "drops_api",
          text: "Catalogue refreshed: 2 campaigns, 9 drops",
        },
        { level: LogLevel.INFO, target: "watcher", text: "Watching xqc for channel points" },
        {
          level: LogLevel.WARN,
          target: "viewer_socket",
          text: "Viewer socket closed, reconnecting",
        },
        {
          level: LogLevel.INFO,
          target: "watcher",
          text: "Drop progress: 42/60 min on the farming account's channel",
        },
        {
          level: LogLevel.INFO,
          target: "updater",
          text: "No update available (running the latest release)",
        },
      ].map((line, index) => ({
        id: index + 1,
        at: iso(now() - index * 90_000),
        account: index % 2 === 1 ? login : undefined,
        ...line,
      }));

      return demoLogsPage(
        lines,
        request.params as LogsQueryType,
        demo.accounts,
      ) satisfies LogsResponseType;
    }

    case TauriCommand.REQUESTS: {
      const accountId = demo.accounts[0]?.id;
      const entries: Omit<RequestEntryType<RequestKind>, "id">[] = [
        {
          source: RequestSource.LIVE,
          at: iso(now() - 3_000),
          account_id: accountId,
          kind: RequestKind.API,
          method: "GET",
          target: "kick.com/api/v2/channels/xqc",
          outcome: RequestOutcome.OK,
          status: 200,
          duration_ms: 160,
        },
        {
          source: RequestSource.LIVE,
          at: iso(now() - 30_000),
          account_id: accountId,
          kind: RequestKind.VIEWER_SOCKET,
          target: "websockets.kick.com/viewer/v1/connect",
          socket: SocketEvent.RECONNECT,
          outcome: RequestOutcome.OK,
          duration_ms: 420,
        },
        {
          source: RequestSource.STORED,
          at: iso(now() - 100_000),
          kind: RequestKind.CATALOG,
          method: "GET",
          target: "api.kick-alerts.com/drops/campaigns",
          outcome: RequestOutcome.STATUS,
          status: 304,
          duration_ms: 90,
        },
        {
          source: RequestSource.STORED,
          at: iso(now() - 160_000),
          account_id: accountId,
          kind: RequestKind.AUTH,
          method: "GET",
          target: "kick.com/api/v1/user",
          outcome: RequestOutcome.TIMEOUT,
          duration_ms: 8_000,
        },
      ];

      return demoRequestsPage(
        entries.map((entry, index) => ({ id: index + 1, ...entry })),
        request.params as RequestsQueryType,
      ) satisfies RequestsResponseType;
    }

    case TauriCommand.VIEW_STATE: {
      return { views: {} } satisfies ViewStateType;
    }

    // ! A demo page forgets: nothing is kept from one visit to the next.
    case TauriCommand.UPDATE_VIEW_STATE: {
      return {};
    }

    case TauriCommand.LOCAL_API_TOKENS: {
      return { tokens: [] satisfies LocalApiTokenViewType[] };
    }

    case TauriCommand.CREATE_LOCAL_API_TOKEN: {
      const payload = request.data as CreateLocalApiTokenRequestType;
      const token: LocalApiTokenViewType = {
        id: `demo-token-${Math.random().toString(36).slice(2, 8)}`,
        name: payload.name,
        permissions: payload.permissions,
        preset: payload.preset,
        allowlist: payload.allowlist,
        created_at: iso(now()),
      };

      return { secret: `demo-secret-${randomKey()}`, token };
    }

    case TauriCommand.REVOKE_LOCAL_API_TOKEN: {
      return {};
    }

    case TauriCommand.LOCAL_API_WEBHOOKS: {
      return { webhooks: [] satisfies WebhookViewType[] };
    }

    case TauriCommand.CREATE_WEBHOOK: {
      const payload = request.data as CreateWebhookRequestType;
      const webhook: WebhookViewType = {
        id: `demo-webhook-${Math.random().toString(36).slice(2, 8)}`,
        url: payload.url,
        events: payload.events,
        enabled: true,
        allow_private: payload.allow_private,
        created_at: iso(now()),
      };

      return { secret: `demo-secret-${randomKey()}`, webhook };
    }

    case TauriCommand.UPDATE_WEBHOOK: {
      return {};
    }

    case TauriCommand.DELETE_WEBHOOK: {
      return null;
    }

    case TauriCommand.TEST_WEBHOOK: {
      const { id } = request.data as WebhookIdRequestType;
      const delivery: WebhookDeliveryType = {
        at: iso(now()),
        event: "TEST",
        outcome: WebhookDeliveryOutcome.DELIVERED,
        attempts: 1,
      };

      demoDeliveries.set(id, [delivery, ...(demoDeliveries.get(id) ?? [])]);

      return delivery;
    }

    case TauriCommand.REGENERATE_WEBHOOK_SECRET: {
      return { secret: `demo-secret-${randomKey()}` };
    }

    case TauriCommand.WEBHOOK_DELIVERIES: {
      const { id } = request.params as WebhookIdRequestType;

      return { deliveries: demoDeliveries.get(id) ?? [] };
    }

    default: {
      throw new Error(`the demo backend does not support ${command}`);
    }
  }
};

// ! The first visit is over: the demo goes on as usual.
export const demoChoosePassword = (): void => {
  demo.scenario = null;
};

export const demoAuthStatus = (): AuthStatusType => ({
  authorized: scenarioPassword() !== PasswordOrigin.TO_CHOOSE,
  public: false,
  via_header: false,
  header_user: null,
  header_name: null,
  ingress_trust: false,
  permissions: [LocalApiPermission.ADMIN],
  password: { origin: scenarioPassword(), min_chars: 12, file: "choose-password", resets: false },
});

seedHistory();

export const demoStartupProblem = scenarioStartupProblem;

startScenario(farmedCampaign);
