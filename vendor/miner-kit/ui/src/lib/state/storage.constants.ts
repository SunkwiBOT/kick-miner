import { BINARY_NAME } from "../../platform/platform.constants";

// ! Each app keeps its own keys: two dashboards served from one address never share a choice.
export const STORAGE_PREFIX = `${BINARY_NAME}.`;

export const KEY_STORAGE_ACCOUNT = `${STORAGE_PREFIX}account`;
export const KEY_STORAGE_PREFERENCES = `${STORAGE_PREFIX}preferences`;
export const KEY_STORAGE_LANGUAGE = `${STORAGE_PREFIX}language`;
export const KEY_STORAGE_TABS = `${STORAGE_PREFIX}tabs`;
export const KEY_STORAGE_UPDATE_BANNER = `${STORAGE_PREFIX}updateBannerDismissed`;
export const KEY_STORAGE_UPDATE_NOTIFIED = `${STORAGE_PREFIX}updateNotifiedVersion`;
export const KEY_STORAGE_SIDEBAR_RAIL = `${STORAGE_PREFIX}sidebarRail`;
export const KEY_STORAGE_SKIPPED_CAMPAIGNS = `${STORAGE_PREFIX}skippedCampaigns`;
export const KEY_STORAGE_INVENTORY_SORT = `${STORAGE_PREFIX}inventorySort`;
export const KEY_STORAGE_LAST_HEARD = `${STORAGE_PREFIX}lastHeardAt`;
