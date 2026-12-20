import { RouteParam } from "../../../lib/state/routes.constants";
import type { TabGroupType } from "../../../lib/state/tabs.utils";

export enum InventorySort {
  NEWEST = "NEWEST",
  OLDEST = "OLDEST",
  GAME = "GAME",
  NAME = "NAME",
}

export const CLAIMED_SORT_PARAM: TabGroupType<InventorySort> = {
  param: RouteParam.CLAIMED_SORT,
  slugs: {
    [InventorySort.NEWEST]: "newest",
    [InventorySort.OLDEST]: "oldest",
    [InventorySort.GAME]: "category",
    [InventorySort.NAME]: "name",
  },
};
