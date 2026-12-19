import { RouteParam } from "../state/routes.constants";
import type { TabGroupType } from "../state/tabs.utils";
import { DAY_MS, HOUR_MS } from "../time/time.constants";

export enum TimelineView {
  TIMELINE = "TIMELINE",
  CARDS = "CARDS",
}

export const TIMELINE_VIEW_PARAM: TabGroupType<TimelineView> = {
  param: RouteParam.VIEW,
  slugs: { [TimelineView.TIMELINE]: "timeline", [TimelineView.CARDS]: "cards" },
};

export enum TimelineZoom {
  DAY = "DAY",
  THREE_DAYS = "THREE_DAYS",
  TWO_WEEKS = "TWO_WEEKS",
}

export const TIMELINE_ZOOMS: readonly TimelineZoom[] = [
  TimelineZoom.DAY,
  TimelineZoom.THREE_DAYS,
  TimelineZoom.TWO_WEEKS,
];

export const TIMELINE_ZOOM_PARAM: TabGroupType<TimelineZoom> = {
  param: RouteParam.ZOOM,
  slugs: {
    [TimelineZoom.DAY]: "24h",
    [TimelineZoom.THREE_DAYS]: "3d",
    [TimelineZoom.TWO_WEEKS]: "2w",
  },
};

export type ZoomFrameType = { lead: number; align: number; span: number; tick: number };

export const ZOOM_FRAMES: Record<TimelineZoom, ZoomFrameType> = {
  [TimelineZoom.DAY]: { lead: 2 * HOUR_MS, align: HOUR_MS, span: DAY_MS, tick: 2 * HOUR_MS },
  [TimelineZoom.THREE_DAYS]: {
    lead: 6 * HOUR_MS,
    align: 3 * HOUR_MS,
    span: 3 * DAY_MS,
    tick: 6 * HOUR_MS,
  },
  [TimelineZoom.TWO_WEEKS]: {
    lead: 9 * HOUR_MS,
    align: HOUR_MS,
    span: 14 * DAY_MS + 9 * HOUR_MS,
    tick: DAY_MS,
  },
};

export enum BarLabelPlacement {
  INSIDE = "INSIDE",
  LEFT = "LEFT",
  RIGHT = "RIGHT",
  BELOW = "BELOW",
}

export enum BarKey {
  PREVIOUS = "ArrowLeft",
  NEXT = "ArrowRight",
  FIRST = "Home",
  LAST = "End",
}

// ! A category row with one bar, before it is laid out and measured.
export const TIMELINE_ROW_ESTIMATE_PX = 56;

export const DEFAULT_LANE_WIDTH = 752;

export const TIMELINE_PILL_MS = 6 * HOUR_MS;

export const PERCENT = 100;

export const MIN_BAR_PERCENT = 0.4;

// ! Inside a bar, its label sits this far from each end; outside, this far from the bar.
export const BAR_PADDING_PX = 8;

export const TICK_LABEL_PADDING_PX = 12;

export const SINGLE_LANE_HEIGHT = 28;
export const STACKED_LANE_HEIGHT = 22;
export const LANE_GAP = 4;
export const SINGLE_LANE_PADDING = 8;
export const STACKED_LANE_PADDING = 7;

export const LABEL_ROOM_PX = 64;

// ! In the order the filter shows them.
export enum CampaignFilter {
  ALL = "ALL",
  RUNNING = "RUNNING",
  UPCOMING = "UPCOMING",
  CLAIMED = "CLAIMED",
}

export const CAMPAIGN_FILTER_PARAM: TabGroupType<CampaignFilter> = {
  param: RouteParam.STATUS,
  slugs: {
    [CampaignFilter.ALL]: "all",
    [CampaignFilter.RUNNING]: "running",
    [CampaignFilter.UPCOMING]: "upcoming",
    [CampaignFilter.CLAIMED]: "claimed",
  },
};
