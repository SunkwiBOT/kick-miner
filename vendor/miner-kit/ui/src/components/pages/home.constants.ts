import { RouteParam } from "../../lib/state/routes.constants";
import type { TabGroupType } from "../../lib/state/tabs.utils";

export const RECENT_MAX = 14;

// ! One account per row for wide screens, the cards otherwise; the address names the one shown.
export enum HomeView {
  LIST = "LIST",
  GRID = "GRID",
}

export const HOME_VIEWS: readonly HomeView[] = [HomeView.LIST, HomeView.GRID];

export enum BulkDialog {
  SYNC = "SYNC",
  APPLY = "APPLY",
  CHANNELS = "CHANNELS",
  EXPORT = "EXPORT",
  IMPORT = "IMPORT",
  REMOVE = "REMOVE",
}

export const HOME_VIEW_PARAM: TabGroupType<HomeView> = {
  param: RouteParam.VIEW,
  slugs: { [HomeView.LIST]: "list", [HomeView.GRID]: "grid" },
};
