import { AutoLock } from "../bindings/AutoLock";
import { IconName } from "../icons.constants";
import {
  PLATFORM_ACCOUNT_FIELDS,
  PLATFORM_ACCOUNT_PAGES,
  PLATFORM_BETA_PAGES,
  PLATFORM_PAGE_ICONS,
  PLATFORM_PAGE_PATHS,
  PLATFORM_PAGES,
} from "../../platform/pages";

const SHARED_PAGES = {
  HOME: "HOME",
  CATALOGUE: "CATALOGUE",
  HISTORY: "HISTORY",
  STATS: "STATS",
  STATS_STREAMER: "STATS_STREAMER",
  SETTINGS: "SETTINGS",
  ACCOUNT: "ACCOUNT",
  ACCOUNT_DROPS: "ACCOUNT_DROPS",
  ACCOUNT_POINTS: "ACCOUNT_POINTS",
  ACCOUNT_HISTORY: "ACCOUNT_HISTORY",
  ACCOUNT_SETTINGS: "ACCOUNT_SETTINGS",
} as const;

// ! The shared pages and the platform's own, one set of values like an enum's.
export const Page = { ...SHARED_PAGES, ...PLATFORM_PAGES } as const;
export type Page = (typeof Page)[keyof typeof Page];

export const ACCOUNT_PAGES: ReadonlySet<Page> = new Set([
  Page.ACCOUNT,
  Page.ACCOUNT_DROPS,
  Page.ACCOUNT_POINTS,
  Page.ACCOUNT_HISTORY,
  Page.ACCOUNT_SETTINGS,
  ...PLATFORM_ACCOUNT_PAGES,
]);

export const BETA_PAGES: ReadonlySet<Page> = new Set([
  Page.STATS,
  Page.STATS_STREAMER,
  ...PLATFORM_BETA_PAGES,
]);

export const PAGE_ICONS: Record<Page, IconName> = {
  [Page.HOME]: IconName.HOME,
  [Page.CATALOGUE]: IconName.GIFT,
  [Page.HISTORY]: IconName.HISTORY,
  [Page.STATS]: IconName.CHART,
  [Page.STATS_STREAMER]: IconName.CHART,
  [Page.SETTINGS]: IconName.SETTINGS,
  [Page.ACCOUNT]: IconName.DASHBOARD,
  [Page.ACCOUNT_DROPS]: IconName.GIFT,
  [Page.ACCOUNT_POINTS]: IconName.CHANNEL_POINTS,
  [Page.ACCOUNT_HISTORY]: IconName.HISTORY,
  [Page.ACCOUNT_SETTINGS]: IconName.SETTINGS,
  ...PLATFORM_PAGE_ICONS,
};

export const PAGE_PATHS: Record<Page, string> = {
  [Page.HOME]: "/",
  [Page.CATALOGUE]: "/drops",
  [Page.HISTORY]: "/history",
  [Page.STATS]: "/stats",
  [Page.STATS_STREAMER]: "/stats/streamer",
  [Page.SETTINGS]: "/settings",
  [Page.ACCOUNT]: "",
  [Page.ACCOUNT_DROPS]: "/drops",
  [Page.ACCOUNT_POINTS]: "/points",
  [Page.ACCOUNT_HISTORY]: "/history",
  [Page.ACCOUNT_SETTINGS]: "/settings",
  ...PLATFORM_PAGE_PATHS,
};

export const ACCOUNT_PATH = "/account";

export enum HistoryMode {
  PUSH = "PUSH",
  REPLACE = "REPLACE",
}

export enum MouseButton {
  PRIMARY = 0,
  BACK = 3,
  FORWARD = 4,
}

const SHARED_ACCOUNT_FIELDS = {
  PROXY: "PROXY",
  AUTO_CLAIM: "AUTO_CLAIM",
  SKIP_UNFINISHABLE: "SKIP_UNFINISHABLE",
  BONUS_CHESTS: "BONUS_CHESTS",
  STREAMERS_FIRST: "STREAMERS_FIRST",
  SUBSCRIBER_PRIORITY: "SUBSCRIBER_PRIORITY",
  SYNC_ACCOUNT: "SYNC_ACCOUNT",
} as const;

export const AccountField = { ...SHARED_ACCOUNT_FIELDS, ...PLATFORM_ACCOUNT_FIELDS } as const;
export type AccountField = (typeof AccountField)[keyof typeof AccountField];

export enum ChangeKind {
  SETTINGS = "SETTINGS",
  STREAMER_ADDED = "STREAMER_ADDED",
  STREAMER_EDITED = "STREAMER_EDITED",
  STREAMER_GOALS = "STREAMER_GOALS",
  STREAMER_REMOVED = "STREAMER_REMOVED",
  STREAMER_MOVED = "STREAMER_MOVED",
  STREAMER_ENABLED = "STREAMER_ENABLED",
  STREAMER_DISABLED = "STREAMER_DISABLED",
  STREAMERS_EDITED = "STREAMERS_EDITED",
  STREAMERS_REMOVED = "STREAMERS_REMOVED",
  STREAMERS_IMPORTED = "STREAMERS_IMPORTED",
  COPIED_DROPS = "COPIED_DROPS",
  COPIED_POINTS = "COPIED_POINTS",
  CAMPAIGN_MOVED = "CAMPAIGN_MOVED",
  ORDER_RESET = "ORDER_RESET",
  IGNORED = "IGNORED",
  UNIGNORED = "UNIGNORED",
  SELECTED = "SELECTED",
  UNSELECTED = "UNSELECTED",
  PRIORITIZED = "PRIORITIZED",
  GAME_EXCLUDED = "GAME_EXCLUDED",
  GAMES_EXCLUDED = "GAMES_EXCLUDED",
  FARM_ROW_MOVED = "FARM_ROW_MOVED",
  VIEWING_RULE_MOVED = "VIEWING_RULE_MOVED",
  SINGLE_PRIORITY_MOVED = "SINGLE_PRIORITY_MOVED",
  SETTING_ON = "SETTING_ON",
  SETTING_OFF = "SETTING_OFF",
  SETTING_VALUE = "SETTING_VALUE",
  EXCLUSION_ADDED = "EXCLUSION_ADDED",
  EXCLUSION_CHANGED = "EXCLUSION_CHANGED",
  EXCLUSION_REMOVED = "EXCLUSION_REMOVED",
  // ! The Home's actions on the accounts chosen there: a switch, settings copied from one account
  // or read from a file.
  CHOSEN_SETTING_ON = "CHOSEN_SETTING_ON",
  CHOSEN_SETTING_OFF = "CHOSEN_SETTING_OFF",
  COPIED_SETTINGS = "COPIED_SETTINGS",
  SETTINGS_IMPORTED = "SETTINGS_IMPORTED",
}

export enum ToastKind {
  INFO = "INFO",
  SUCCESS = "SUCCESS",
  ERROR = "ERROR",
}

export const TOAST_DURATION_MS: Record<ToastKind, number> = {
  [ToastKind.INFO]: 4_000,
  [ToastKind.SUCCESS]: 4_000,
  [ToastKind.ERROR]: 8_000,
};

export const TOAST_ACTION_DURATION_MS = 15_000;

export const RELOAD_WAIT_MS = 2_000;

export const LINK_TOAST_KEY = "link-opened";

export const LOCK_WARNING_TOAST_KEY = "lock-warning";

export const BULK_TOAST_KEY = "bulk-offer";

export const LIVE_EVENTS_MAX = 200;

export const SETTINGS_SAVE_DELAY_MS = 400;
export const SETTINGS_SETTLE_MS = 2_000;

export const AUTO_LOCK_MINUTES: Record<AutoLock, number | null> = {
  [AutoLock.NEVER]: null,
  [AutoLock.MINUTES1]: 1,
  [AutoLock.MINUTES5]: 5,
  [AutoLock.MINUTES10]: 10,
  [AutoLock.MINUTES15]: 15,
  [AutoLock.MINUTES30]: 30,
};

export const ACTIVITY_REPORT_GAP_MS = 30_000;

export const LOCK_CHECK_DELAY_MS = 2_000;

export const LOCK_CHECK_TIMEOUT_MS = 5_000;

// ! An upper bound only: `warningLeadMs` clamps it to half the active
// auto-lock duration, so a short one still gets a warning before it fires.
export const LOCK_WARNING_LEAD_MS = 60_000;

// ! Tailwind's `md`: the sidebar and the phone drawer switch where the `max-md:` rules do.
export const WIDE_LAYOUT_QUERY = "min-width: 48rem";

// ! A long scroll shows the latest snapshot at least this often.
export const SCROLL_HOLD_MAX_MS = 2000;
