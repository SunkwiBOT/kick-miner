import { LogLevel } from "../bindings/LogLevel";
import { BadgeMeaning } from "../badge-meanings.constants";

export enum JournalEntryKind {
  EVENT = "EVENT",
  LINE = "LINE",
  REQUEST = "REQUEST",
}

// ! The app's own log lines, offered beside the request kinds in one source filter.
export const LINES_SOURCE = "LINES";

export const JOURNAL_LEVELS: readonly LogLevel[] = [LogLevel.ERROR, LogLevel.WARN, LogLevel.INFO];

export const LEVEL_MEANINGS: Record<LogLevel, BadgeMeaning> = {
  [LogLevel.ERROR]: BadgeMeaning.ERROR,
  [LogLevel.WARN]: BadgeMeaning.ATTENTION,
  [LogLevel.INFO]: BadgeMeaning.LABEL,
  [LogLevel.DEBUG]: BadgeMeaning.LABEL,
  [LogLevel.TRACE]: BadgeMeaning.LABEL,
};

export const HISTORY_PAGE_SIZE = 100;
export const TECHNICAL_PAGE_SIZE = 100;
export const TECHNICAL_REFRESH_MS = 5_000;
export const PREDICTIONS_REFRESH_MS = 15_000;

// ! The level column of a report lines up on its longest name, as the core's own reports do.
export const REPORT_LEVEL_WIDTH = 5;

// ! Which view an export holds: the readable events, or the technical lines and requests.
export enum JournalExportView {
  EVENTS = "EVENTS",
  TECHNICAL = "TECHNICAL",
}
