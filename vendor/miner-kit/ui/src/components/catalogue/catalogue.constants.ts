import { RouteParam } from "../../lib/state/routes.constants";
import type { TabGroupType } from "../../lib/state/tabs.utils";
import { DAY_MS } from "../../lib/time/time.constants";

export enum CampaignSort {
  QUEUE = "QUEUE",
  ENDING = "ENDING",
  NEW = "NEW",
  CATEGORY = "CATEGORY",
}

export const CAMPAIGN_SORT_PARAM: TabGroupType<CampaignSort> = {
  param: RouteParam.SORT,
  slugs: {
    [CampaignSort.QUEUE]: "queue",
    [CampaignSort.ENDING]: "ending",
    [CampaignSort.NEW]: "new",
    [CampaignSort.CATEGORY]: "category",
  },
};

export const CATALOGUE_SORTS = [
  CampaignSort.ENDING,
  CampaignSort.NEW,
  CampaignSort.CATEGORY,
] as const;

export const QUEUE_SORTS = [CampaignSort.QUEUE, ...CATALOGUE_SORTS] as const;

// ! The cards' grid: columns of at least 150 px, 16 px apart, and a card's height before it is measured.
export const CAMPAIGN_CARD_GRID = { min: 150, gap: 16 };
export const CAMPAIGN_CARD_ESTIMATE_PX = 344;

// ! The time left turns red in a campaign's last day, as on the sites.
export const URGENT_MS = DAY_MS;
export const NEW_MS = DAY_MS;

export enum CampaignAction {
  IGNORE = "IGNORE",
  RESTORE = "RESTORE",
  SELECT = "SELECT",
  UNSELECT = "UNSELECT",
  FIRST = "FIRST",
  EXCLUDE_GAME = "EXCLUDE_GAME",
}
