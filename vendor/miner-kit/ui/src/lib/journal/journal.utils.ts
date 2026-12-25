import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { AppInfoType } from "../bindings/AppInfoType";
import { EventCategory } from "../bindings/EventCategory";
import { EventKind } from "../bindings/EventKind";
import { LogLevel } from "../bindings/LogLevel";
import type { JournalPredictionType } from "../bindings/JournalPredictionType";
import type { LogLineType } from "../bindings/LogLineType";
import { MinerKind } from "../bindings/MinerKind";
import type { MinerEventType } from "../bindings/MinerEventType";
import type { RequestEntryType } from "../bindings/RequestEntryType";
import type { RequestKind } from "../bindings/RequestKind";
import { RequestOutcome } from "../bindings/RequestOutcome";
import { EVENT_MEANINGS } from "../events/events.constants";
import { t } from "../i18n/i18n.svelte";
import { csvText } from "../csv.utils";
import { MINUTE_MS } from "../time/time.constants";
import { formatReportClock, formatReportTime } from "../time/time.utils";
import { BadgeMeaning } from "../badge-meanings.constants";
import { JournalEntryKind, JournalExportView, REPORT_LEVEL_WIDTH } from "./journal.constants";

export type JournalRequestType = RequestEntryType<RequestKind>;

// ! `ms` orders the list: a group of requests sits where its last one fell, `at` is when it began.
export type JournalEntryType = { key: string; at: string; ms: number; level: LogLevel } & (
  | {
      kind: JournalEntryKind.EVENT;
      event: MinerEventType;
      // ! A recorded prediction told as a « no bet » event, with its sides and result.
      prediction?: JournalPredictionType;
    }
  | { kind: JournalEntryKind.LINE; line: LogLineType }
  | { kind: JournalEntryKind.REQUEST; request: JournalRequestType }
);

export type JournalSourceType = { entries: JournalEntryType[]; more: boolean };

export const LEVEL_LABELS: Partial<Record<LogLevel, () => string>> = {
  [LogLevel.ERROR]: () => t.logs_level_error(),
  [LogLevel.WARN]: () => t.logs_level_warn(),
  [LogLevel.INFO]: () => t.logs_level_info(),
};

// ! An event has no level of its own: the meaning of its kind's badge stands for one.
export const eventLevel = (kind: EventKind): LogLevel => {
  switch (EVENT_MEANINGS[kind]) {
    case BadgeMeaning.ERROR:
      return LogLevel.ERROR;
    case BadgeMeaning.ATTENTION:
      return LogLevel.WARN;
    default:
      return LogLevel.INFO;
  }
};

export const requestLevel = (request: JournalRequestType): LogLevel =>
  request.outcome === RequestOutcome.OK ? LogLevel.INFO : LogLevel.ERROR;

export const eventEntry = (event: MinerEventType): JournalEntryType => ({
  kind: JournalEntryKind.EVENT,
  key: `event-${event.id}`,
  at: event.at,
  ms: Date.parse(event.at),
  level: eventLevel(event.kind),
  event,
});

export const predictionEntry = (prediction: JournalPredictionType): JournalEntryType => ({
  kind: JournalEntryKind.EVENT,
  key: `prediction-${prediction.account_id}-${prediction.id}`,
  at: prediction.ended_at,
  ms: Date.parse(prediction.ended_at),
  level: eventLevel(EventKind.PREDICTION_SKIPPED),
  prediction,
  event: {
    id: 0,
    at: prediction.ended_at,
    account_id: prediction.account_id,
    account_login: prediction.account_login,
    kind: EventKind.PREDICTION_SKIPPED,
    category: EventCategory.POINTS,
    title: "",
    context: {
      miner: MinerKind.POINTS,
      channel: prediction.channel,
      skip: prediction.skip,
      balance: prediction.balance,
      count: prediction.count,
      required: prediction.required,
    },
    silent: true,
  },
});

export const lineEntry = (line: LogLineType): JournalEntryType => ({
  kind: JournalEntryKind.LINE,
  key: `line-${line.id}`,
  at: line.at,
  ms: Date.parse(line.at),
  level: line.level,
  line,
});

export const requestEntry = (request: JournalRequestType): JournalEntryType => ({
  kind: JournalEntryKind.REQUEST,
  key: `request-${request.source}-${request.id}`,
  at: request.at,
  ms: Date.parse(request.group?.until ?? request.at),
  level: requestLevel(request),
  request,
});

// ! A source with older pages still unread may hold entries between any two already read: the
// list stops at the newest of those sources' oldest entries, the rest showing once they are read.
export const sourceHorizon = (sources: JournalSourceType[]): number =>
  Math.max(
    -Infinity,
    ...sources
      .filter((source) => source.more && source.entries.length > 0)
      .map((source) => Math.min(...source.entries.map((entry) => entry.ms))),
  );

export const mergeEntries = (sources: JournalSourceType[]): JournalEntryType[] => {
  const horizon = sourceHorizon(sources);

  return sources
    .flatMap((source) => source.entries.filter((entry) => entry.ms >= horizon))
    .sort((a, b) => b.ms - a.ms);
};

// ! A « no bet » line of an older version names no prediction: it is the one's that was open when it
// came. Must equal `CLOCK_SLACK_MS` of the core (`predictions/journal.rs`): this machine stamps the
// line, the platform the prediction.
const CLOCK_SLACK_MS = 5 * MINUTE_MS;

const titleKey = (accountId: string, channel: string | undefined, title: string | undefined) =>
  JSON.stringify([accountId, channel, title]);

// ! A prediction's line tells why no bet went: its « no bet » event leaves as it comes. Asked of
// the merged list, which holds every prediction ended since any event it shows.
export const withoutToldSkips = (entries: JournalEntryType[]): JournalEntryType[] => {
  const ids = new Set<string>();
  const spans = new Map<string, { from: number; to: number }[]>();

  for (const entry of entries) {
    if (entry.kind === JournalEntryKind.EVENT && entry.prediction) {
      const { id, account_id: accountId, channel, title, created_at: openedAt } = entry.prediction;
      const key = titleKey(accountId, channel, title);
      const span = { from: Date.parse(openedAt) - CLOCK_SLACK_MS, to: entry.ms + CLOCK_SLACK_MS };

      ids.add(JSON.stringify([accountId, id]));
      spans.set(key, [...(spans.get(key) ?? []), span]);
    }
  }

  return ids.size === 0
    ? entries
    : entries.filter((entry) => {
        if (
          entry.kind !== JournalEntryKind.EVENT ||
          entry.prediction ||
          entry.event.kind !== EventKind.PREDICTION_SKIPPED
        ) {
          return true;
        }

        const { account_id: accountId, context, detail } = entry.event;

        return context.prediction_id
          ? !ids.has(JSON.stringify([accountId, context.prediction_id]))
          : !spans
              .get(titleKey(accountId, context.channel, detail))
              ?.some(({ from, to }) => entry.ms >= from && entry.ms <= to);
      });
};

const requestText = (request: JournalRequestType, zone: string): string => {
  const parts: string[] = [request.kind];

  if (request.target) {
    parts.push(request.target);
  }

  if (request.socket) {
    parts.push(request.socket);
  }

  if (request.status !== undefined) {
    parts.push(String(request.status));
  }

  if (request.outcome !== RequestOutcome.OK) {
    parts.push(request.outcome);
  }

  if (request.detail) {
    parts.push(`(${request.detail})`);
  }

  const timing = request.group
    ? `×${request.group.count} until ${formatReportClock(request.group.until, zone)}, mean ${request.duration_ms} ms, max ${request.group.max_ms} ms`
    : `${request.duration_ms} ms`;

  return `${parts.join(" ")} ${timing}`;
};

export type JournalReportType = {
  accounts: AccountSnapshotType[];
  info: AppInfoType | null;
  zone: string;
  // ! The sentence an event reads in the list, as plain text.
  eventText: (event: MinerEventType, prediction?: JournalPredictionType) => string;
};

const entryText = (
  entry: JournalEntryType,
  { accounts, zone, eventText }: JournalReportType,
): { login: string | undefined; text: string } => {
  switch (entry.kind) {
    case JournalEntryKind.EVENT:
      return { login: entry.event.account_login, text: eventText(entry.event, entry.prediction) };
    case JournalEntryKind.LINE:
      return { login: entry.line.account, text: entry.line.text };
    case JournalEntryKind.REQUEST:
      return {
        login: accounts.find((account) => account.id === entry.request.account_id)?.login,
        text: requestText(entry.request, zone),
      };
  }
};

// ! The core's bug-report layout, oldest line first: what the list shows, filters included.
export const journalReport = (entries: JournalEntryType[], report: JournalReportType): string => {
  const { info, zone } = report;
  const lines = [...entries].reverse().map((entry) => {
    const { login, text } = entryText(entry, report);

    return `${formatReportTime(entry.at, zone)} ${entry.level.padEnd(REPORT_LEVEL_WIDTH)} ${login ? `[${login}] ` : ""}${text}`;
  });
  const header = info
    ? `${info.name} ${info.version} (${info.platform}), time zone: ${zone}`
    : null;

  return [...(header ? [header] : []), ...lines].join("\n");
};

export type TechnicalEntryType = Exclude<JournalEntryType, { kind: JournalEntryKind.EVENT }>;

// ! What the export of a view tells beside the entries themselves: the names the list shows, and
// the ids the page knows of a channel and a category.
export type JournalExportContextType = JournalReportType & {
  eventPlace: (event: MinerEventType) => {
    channelId: string | null;
    channelDisplayName: string | null;
    categoryId: string | null;
    categorySlug: string | null;
    categoryName: string | null;
  };
  sourceLabel: (entry: TechnicalEntryType) => string;
};

// ! The code of a technical line's source: the request's own kind, or `LOG` for a log line.
export const LOG_SOURCE = "LOG";

// ! Machine-friendly: stable codes beside the words the list shows, ids beside names, ISO dates.
// `id` is the event's own id in the journal, or the platform's id of a prediction. Documented in docs/LOCAL-API.md.
export type JournalEventRecordType = {
  id: number | string;
  date: string;
  accountId: string;
  accountLogin: string;
  accountDisplayName: string | null;
  accountNickname: string | null;
  type: EventCategory;
  event: EventKind;
  eventText: string;
  channelId: string | null;
  channelLogin: string | null;
  channelDisplayName: string | null;
  categoryId: string | null;
  categorySlug: string | null;
  categoryName: string | null;
};

export type JournalTechnicalRecordType = {
  date: string;
  accountId: string | null;
  accountLogin: string | null;
  level: LogLevel;
  source: typeof LOG_SOURCE | RequestKind;
  sourceLabel: string;
  line: string;
  // ! JSON only: the log line or the request as the miner keeps it.
  raw: LogLineType | JournalRequestType;
};

// ! A log line names its account by login, an event or a request by id.
const ownerOf = (
  accounts: AccountSnapshotType[],
  id: string | null,
  login: string | undefined,
): AccountSnapshotType | undefined =>
  accounts.find((account) => (id === null ? account.login === login : account.id === id));

// ! One view's export: the records of the CSV and the JSON, the same fields in the same order.
export type JournalExportType =
  | { view: JournalExportView.EVENTS; records: JournalEventRecordType[] }
  | { view: JournalExportView.TECHNICAL; records: JournalTechnicalRecordType[] };

const eventRecord = (
  entry: Extract<JournalEntryType, { kind: JournalEntryKind.EVENT }>,
  context: JournalExportContextType,
): JournalEventRecordType => {
  const { event } = entry;
  const { text } = entryText(entry, context);
  const owner = ownerOf(context.accounts, event.account_id, event.account_login);

  return {
    id: entry.prediction?.id ?? event.id,
    date: event.at,
    accountId: event.account_id,
    accountLogin: owner?.login ?? event.account_login,
    accountDisplayName: owner?.display_name ?? event.context.account_name ?? null,
    accountNickname: owner?.nickname ?? null,
    type: event.category,
    event: event.kind,
    eventText: text,
    channelLogin: event.context.channel ?? null,
    ...context.eventPlace(event),
  };
};

const technicalRecord = (
  entry: TechnicalEntryType,
  context: JournalExportContextType,
): JournalTechnicalRecordType => {
  const { login, text } = entryText(entry, context);
  const accountId =
    entry.kind === JournalEntryKind.LINE ? null : (entry.request.account_id ?? null);
  const owner = ownerOf(context.accounts, accountId, login);

  return {
    date: entry.at,
    accountId: owner?.id ?? accountId,
    accountLogin: owner?.login ?? login ?? null,
    level: entry.level,
    source: entry.kind === JournalEntryKind.LINE ? LOG_SOURCE : entry.request.kind,
    sourceLabel: context.sourceLabel(entry),
    line: text,
    raw: entry.kind === JournalEntryKind.LINE ? entry.line : entry.request,
  };
};

export const journalExport = (
  entries: JournalEntryType[],
  view: JournalExportView,
  context: JournalExportContextType,
): JournalExportType =>
  view === JournalExportView.EVENTS
    ? {
        view,
        records: entries.flatMap((entry) =>
          entry.kind === JournalEntryKind.EVENT ? [eventRecord(entry, context)] : [],
        ),
      }
    : {
        view,
        records: entries.flatMap((entry) =>
          entry.kind === JournalEntryKind.EVENT ? [] : [technicalRecord(entry, context)],
        ),
      };

const EVENT_CSV_FIELDS = [
  "id",
  "date",
  "accountId",
  "accountLogin",
  "accountDisplayName",
  "type",
  "event",
  "eventText",
  "channelId",
  "channelLogin",
  "channelDisplayName",
  "categoryId",
  "categorySlug",
  "categoryName",
  // ! Last: a sheet that reads the columns by place keeps them.
  "accountNickname",
] as const satisfies readonly (keyof JournalEventRecordType)[];

const TECHNICAL_CSV_FIELDS = [
  "date",
  "accountId",
  "accountLogin",
  "level",
  "source",
  "sourceLabel",
  "line",
] as const satisfies readonly (keyof JournalTechnicalRecordType)[];

const cell = (value: string | number | null): string => (value === null ? "" : String(value));

const csvOf = <RecordType, FieldType extends keyof RecordType>(
  fields: readonly FieldType[],
  records: RecordType[],
  value: (record: RecordType, field: FieldType) => string | number | null,
): string =>
  csvText([
    fields.map(String),
    ...records.map((record) => fields.map((field) => cell(value(record, field)))),
  ]);

export const journalCsv = (data: JournalExportType): string =>
  data.view === JournalExportView.EVENTS
    ? csvOf(EVENT_CSV_FIELDS, data.records, (record, field) => record[field])
    : csvOf(TECHNICAL_CSV_FIELDS, data.records, (record, field) => record[field]);

export const journalJson = (data: JournalExportType): string =>
  `${JSON.stringify(data.records, null, 2)}\n`;
