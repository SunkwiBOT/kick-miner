import { ApplyToOthers } from "../lib/state/apply-to-others.constants";

export const PLATFORM_PAGES = {} as const;

export const PLATFORM_ACCOUNT_PAGES = [];

export const PLATFORM_BETA_PAGES = [];

export const PLATFORM_PAGE_ICONS = {};

export const PLATFORM_PAGE_PATHS = {};

export const PLATFORM_ACCOUNT_FIELDS = {
  AUTO_OPEN_CASES: "AUTO_OPEN_CASES",
  FOLLOWS: "FOLLOWS",
  PREDICTION_HISTORY: "PREDICTION_HISTORY",
} as const;

type PlatformAccountField = (typeof PLATFORM_ACCOUNT_FIELDS)[keyof typeof PLATFORM_ACCOUNT_FIELDS];

export const PLATFORM_ACCOUNT_FIELDS_TO_OTHERS: Record<PlatformAccountField, ApplyToOthers> = {
  [PLATFORM_ACCOUNT_FIELDS.AUTO_OPEN_CASES]: ApplyToOthers.BEHAVIOUR,
  [PLATFORM_ACCOUNT_FIELDS.FOLLOWS]: ApplyToOthers.BEHAVIOUR,
  [PLATFORM_ACCOUNT_FIELDS.PREDICTION_HISTORY]: ApplyToOthers.BEHAVIOUR,
};
