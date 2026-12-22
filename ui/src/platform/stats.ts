import type { Component } from "svelte";

import type { EventKind } from "../lib/bindings/EventKind";
import PredictionExport from "../components/stats/PredictionExport.svelte";
import PredictionHistoryNotice from "../components/stats/PredictionHistoryNotice.svelte";
import type {
  StatsActionPropsType,
  StatsCurveLegendEntryType,
  StatsCurveMarkerType,
  StatsTileViewType,
} from "../components/stats/stats.types";
import { t } from "../lib/i18n/i18n.svelte";
import { IconName } from "../lib/icons.constants";

export const PLATFORM_STATS_TILES: StatsTileViewType[] = [
  {
    key: "predictions",
    icon: IconName.TROPHY,
    label: () => t.stats_tile_predictions(),
    total: (stats) => stats?.predictions_won_total ?? 0,
    top: (stats) => stats?.top_predictions_streamer?.login,
  },
];

// ! The page header's own buttons, before the period.
export const PLATFORM_STATS_ACTIONS: Component<StatsActionPropsType>[] = [PredictionExport];

// ! Shown above the page's own content.
export const PLATFORM_STATS_NOTICE: Component<StatsActionPropsType>[] = [PredictionHistoryNotice];

// ! Kick's points come from watching alone: no raid, streak or moment to mark on the curve, only
// the predictions the kit marks itself.
export const PLATFORM_CURVE_MARKERS: Partial<Record<EventKind, StatsCurveMarkerType>> = {};

export const PLATFORM_CURVE_LEGEND: StatsCurveLegendEntryType[] = [];
