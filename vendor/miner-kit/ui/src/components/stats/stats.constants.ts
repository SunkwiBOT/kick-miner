import { RouteParam } from "../../lib/state/routes.constants";
import type { TabGroupType } from "../../lib/state/tabs.utils";
import type { StatsPeriodDaysType, StatsReasonToneType } from "./stats.types";

export const STATS_PERIODS: StatsPeriodDaysType[] = [7, 30, 90];

export const STATS_PERIOD_PARAM: TabGroupType<StatsPeriodDaysType> = {
  param: RouteParam.PERIOD,
  slugs: { 7: "7d", 30: "30d", 90: "90d" },
};

// ! The app's theme gives six chart colours (`--chart-1` to `--chart-6`) far apart on its own
// background: its other tokens may share a hue, a link the primary's or a success its brand's.
export const STATS_REASON_TONES: StatsReasonToneType[] = [
  { bg: "bg-chart-1", fill: "fill-chart-1" },
  { bg: "bg-chart-2", fill: "fill-chart-2" },
  { bg: "bg-chart-3", fill: "fill-chart-3" },
  { bg: "bg-chart-4", fill: "fill-chart-4" },
  { bg: "bg-chart-5", fill: "fill-chart-5" },
  { bg: "bg-chart-6", fill: "fill-chart-6" },
  { bg: "bg-muted-foreground", fill: "fill-muted-foreground" },
];

export const STATS_CATEGORY_TONES: string[] = [
  "bg-chart-1",
  "bg-chart-2",
  "bg-chart-3",
  "bg-chart-4",
  "bg-chart-5",
  "bg-chart-6",
];

export const CURVE_HEIGHT = 240;
export const CURVE_EXPANDED_HEIGHT = 460;
// ! The expanded curve takes as much of the window as it can: never narrower than the page's own.
export const CURVE_EXPANDED_CLASSES = "sm:max-w-[min(96vw,1600px)]";
