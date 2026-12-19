import { PredictionOption } from "./predictions.constants";
import { RouteParam } from "../state/routes.constants";
import type { TabGroupType } from "../state/tabs.utils";

export enum ImportSource {
  SEARCH = "SEARCH",
  PASTE = "PASTE",
  ACCOUNT = "ACCOUNT",
  FOLLOWS = "FOLLOWS",
}

export const IMPORT_BATCH = 20;

export const IMPORT_STAGGER_MS = 35;

export const IMPORT_STAGGER_TOTAL_MS = 1500;

export enum ImportEntryStatus {
  PENDING = "PENDING",
  FOUND = "FOUND",
  ALREADY = "ALREADY",
  MISSING = "MISSING",
  UNCHECKED = "UNCHECKED",
  INVALID = "INVALID",
}

export enum SetupStep {
  START = "START",
  FARM = "FARM",
  DROPS = "DROPS",
  STREAMERS = "STREAMERS",
  SUMMARY = "SUMMARY",
}

export enum SetupSource {
  DEFAULTS = "DEFAULTS",
  CUSTOM = "CUSTOM",
}

export const PROXY_CREDENTIALS_MASK = "•••";

export const GROUP_CHIPS_MAX = 16;

export const U32_MAX = 4_294_967_295;

enum PlatformStreamerOption {
  ENABLED = "ENABLED",
}

// ! This app's own options, then the kit's bet ones: the enum order is the copy order.
export const StreamerOption = { ...PlatformStreamerOption, ...PredictionOption } as const;

export type StreamerOption = (typeof StreamerOption)[keyof typeof StreamerOption];

export enum SetupEnd {
  START = "START",
  LATER = "LATER",
}

export enum InventoryTab {
  CLAIMABLE = "CLAIMABLE",
  WAITING_LINK = "WAITING_LINK",
  CLAIMED = "CLAIMED",
}

export const INVENTORY_TAB_PARAM: TabGroupType<InventoryTab> = {
  param: RouteParam.INVENTORY,
  slugs: {
    [InventoryTab.CLAIMABLE]: "claimable",
    [InventoryTab.WAITING_LINK]: "waiting-link",
    [InventoryTab.CLAIMED]: "claimed",
  },
};
