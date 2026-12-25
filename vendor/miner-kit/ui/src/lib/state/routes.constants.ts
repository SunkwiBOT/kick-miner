import { SITE_PARTNER } from "../../platform/platform.constants";
import { DEMO_SCENARIO_PARAM } from "../demo/demo-scenario";
import { Page } from "./state.constants";
import type { FilterGroupType, TabGroupType } from "./tabs.utils";

// ! Every row of tabs or filters on a page is one named query parameter whose
// values are that row's slugs (`/account/<login>/drops?tab=order&kind=badges`),
// lowercase. The hash names a section of a settings page only, written as the
// page scrolls. No other spelling of an address is read. Each page's parameters
// and section are kept in the app's store (`view-memory.ts`) and brought back on
// its next visit, the search text excepted.
export enum RouteParam {
  TAB = "tab",
  INVENTORY = "inventory",
  KIND = "kind",
  GROUP = "group",
  VIEW = "view",
  ZOOM = "zoom",
  SORT = "sort",
  STATUS = "status",
  PERIOD = "period",
  FILTER = "filter",
  MINING = "mining",
  LEVEL = "level",
  SOURCE = "source",
  TYPE = "type",
  PREDICTIONS = "predictions",
  // ! An account by its login: the streamer curve's one, the accounts a page's filter shows.
  ACCOUNT = "account",
  CHANNEL = "channel",
  FACET = "facet",
  CLAIMED_SORT = "claimed-sort",
  // ! A list's search text: in the address only, never kept for a next visit.
  SEARCH = "search",
}

const lowerSlug = (value: string): string => value.toLowerCase();

export const JOURNAL_LEVEL_FILTER: FilterGroupType<string> = {
  param: RouteParam.LEVEL,
  slug: lowerSlug,
};

export const JOURNAL_SOURCE_FILTER: FilterGroupType<string> = {
  param: RouteParam.SOURCE,
  slug: lowerSlug,
};

export const JOURNAL_TYPE_FILTER: FilterGroupType<string> = {
  param: RouteParam.TYPE,
  slug: lowerSlug,
};

// ! The rows that change which list a page shows: the search typed for the last one goes.
export const LIST_PARAMS: ReadonlySet<RouteParam> = new Set([
  RouteParam.TAB,
  RouteParam.INVENTORY,
  RouteParam.KIND,
]);

// ! Kept per account on an account's pages, every other parameter per page: the claimed rewards'
// sort follows each account's own collection.
export const ACCOUNT_VIEW_PARAMS: ReadonlySet<string> = new Set([RouteParam.CLAIMED_SORT]);

// ! What a change of page keeps from the address: the app's own parameters.
export const APP_PARAMS: readonly string[] = [DEMO_SCENARIO_PARAM];

// ! The tabs of an account's « Drops & badges » page every platform has; a
// platform adds its own (`PLATFORM_ACCOUNT_DROPS_TABS`).
export enum AccountDropsTab {
  ORDER = "order",
  // ! What decides the queue's order: the rows of « What to farm, in order ».
  RULES = "rules",
  CAMPAIGNS = "campaigns",
  INVENTORY = "inventory",
  // ! The priority categories (with their Steam ownership, where the platform has one), beside
  // every exclusion.
  PRIORITIES_EXCLUSIONS = "priorities-exclusions",
}

// ! Its tabs as their own slugs; the page's row adds the platform's.
export const ACCOUNT_DROPS_TAB_PARAM: TabGroupType<AccountDropsTab> = {
  param: RouteParam.TAB,
  slugs: {
    [AccountDropsTab.ORDER]: AccountDropsTab.ORDER,
    [AccountDropsTab.RULES]: AccountDropsTab.RULES,
    [AccountDropsTab.CAMPAIGNS]: AccountDropsTab.CAMPAIGNS,
    [AccountDropsTab.INVENTORY]: AccountDropsTab.INVENTORY,
    [AccountDropsTab.PRIORITIES_EXCLUSIONS]: AccountDropsTab.PRIORITIES_EXCLUSIONS,
  },
};

export enum AccountPointsTab {
  STREAMERS = "streamers",
  // ! The viewing order.
  RULES = "rules",
  EXCLUSIONS = "exclusions",
}

export const ACCOUNT_POINTS_TAB_PARAM: TabGroupType<AccountPointsTab> = {
  param: RouteParam.TAB,
  slugs: {
    [AccountPointsTab.STREAMERS]: AccountPointsTab.STREAMERS,
    [AccountPointsTab.RULES]: AccountPointsTab.RULES,
    [AccountPointsTab.EXCLUSIONS]: AccountPointsTab.EXCLUSIONS,
  },
};

// ! The Journal's two views, the app's own (both miners) and the account's: the readable
// activity, or the technical logs and requests behind it.
export enum JournalTab {
  ACTIVITY = "activity",
  TECHNICAL = "technical",
}

export enum JournalPredictions {
  OWN = "own",
  EVERY = "every",
}

export const JOURNAL_PREDICTIONS_PARAM: TabGroupType<JournalPredictions> = {
  param: RouteParam.PREDICTIONS,
  slugs: {
    [JournalPredictions.OWN]: JournalPredictions.OWN,
    [JournalPredictions.EVERY]: JournalPredictions.EVERY,
  },
};

export const JOURNAL_TAB_PARAM: TabGroupType<JournalTab> = {
  param: RouteParam.TAB,
  slugs: {
    [JournalTab.ACTIVITY]: JournalTab.ACTIVITY,
    [JournalTab.TECHNICAL]: JournalTab.TECHNICAL,
  },
};

// ! The sections of an account's settings page, as its hash names them.
export enum AccountSettingsSection {
  ACCOUNT = "account",
  PROXY = "proxy",
  SLOTS = "slots",
  DROPS = "drops",
  POINTS = "points",
  EXCLUSIONS = "exclusions",
  COPY = "copy",
  REMOVE = "remove",
}

// ! A row of the app's settings (`data-setting-row`) another page opens, in the spotlight
// (`openSetting`).
export enum AppSettingRow {
  DROP_READY = "drop_ready",
  DEFAULT_PROXY = "default_proxy",
  QUIET_WINDOW = "quiet_window",
}

// ! The same of an account's settings.
export enum AccountSettingRow {
  SKIP_UNFINISHABLE = "skip_unfinishable",
  PREDICTION_HISTORY = "prediction_history",
  PREDICTION_DETAILS = "prediction_details",
  PREDICTION_RETENTION = "prediction_retention",
}

// ! The sections of the app's settings page, as its hash names them; the
// product site's is named after it (`#twitch-alerts`, `#kick-alerts`).
export const AppSettingsSection = {
  GENERAL: "general",
  NOTIFICATIONS: "notifications",
  SITE: SITE_PARTNER.toLowerCase().replaceAll("_", "-"),
  SECURITY: "security",
  FEEDBACK: "feedback",
} as const;
export type AppSettingsSection = (typeof AppSettingsSection)[keyof typeof AppSettingsSection];

// ! The pages whose address may name a section; any other page's hash is dropped on arrival.
export const PAGE_SECTIONS: Partial<Record<Page, readonly string[]>> = {
  [Page.SETTINGS]: Object.values(AppSettingsSection),
  [Page.ACCOUNT_SETTINGS]: Object.values(AccountSettingsSection),
};
