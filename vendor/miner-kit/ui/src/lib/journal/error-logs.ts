import { LogLevel } from "../bindings/LogLevel";
import { navigateTab, showFilter } from "../state/router";
import {
  JOURNAL_LEVEL_FILTER,
  JOURNAL_SOURCE_FILTER,
  JOURNAL_TAB_PARAM,
  JournalTab,
} from "../state/routes.constants";
import { Page } from "../state/state.constants";
import { JOURNAL_LEVELS } from "./journal.constants";

// ! What stands behind an error: the technical logs on their errors and warnings alone, every
// source shown; the account's own, or the whole app's.
export const openErrorLogs = (accountId: string | null): void => {
  const page = accountId === null ? Page.HISTORY : Page.ACCOUNT_HISTORY;

  navigateTab(page, JOURNAL_TAB_PARAM, JournalTab.TECHNICAL, accountId ?? undefined);
  showFilter(JOURNAL_SOURCE_FILTER, [], []);
  showFilter(JOURNAL_LEVEL_FILTER, JOURNAL_LEVELS, [LogLevel.ERROR, LogLevel.WARN]);
};
