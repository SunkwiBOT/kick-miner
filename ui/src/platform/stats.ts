import type { Component } from "svelte";

import { BetResult } from "../lib/bindings/BetResult";
import { EventKind } from "../lib/bindings/EventKind";
import type { MinerEventType } from "../lib/bindings/MinerEventType";
import PredictionExport from "../components/stats/PredictionExport.svelte";
import PredictionHistoryNotice from "../components/stats/PredictionHistoryNotice.svelte";
import { PREDICTION_ANNOTATION_STYLES } from "../components/stats/prediction-annotations.constants";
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
// the prediction result, which splits further by `bet_result`.
export const curveMarker = (event: MinerEventType): StatsCurveMarkerType | null => {
  if (event.kind === EventKind.PREDICTION_RESULT) {
    return event.context.bet_result
      ? PREDICTION_ANNOTATION_STYLES[`${EventKind.PREDICTION_RESULT}_${event.context.bet_result}`]
      : null;
  }

  return event.kind === EventKind.PREDICTION_PLACED
    ? PREDICTION_ANNOTATION_STYLES[EventKind.PREDICTION_PLACED]
    : null;
};

export const PLATFORM_CURVE_LEGEND: StatsCurveLegendEntryType[] = [
  {
    marker: PREDICTION_ANNOTATION_STYLES[EventKind.PREDICTION_PLACED],
    label: () => t.stats_curve_legend_prediction_placed(),
  },
  {
    marker: PREDICTION_ANNOTATION_STYLES[`${EventKind.PREDICTION_RESULT}_${BetResult.WIN}`],
    label: () => t.stats_curve_legend_prediction_won(),
  },
  {
    marker: PREDICTION_ANNOTATION_STYLES[`${EventKind.PREDICTION_RESULT}_${BetResult.LOSE}`],
    label: () => t.stats_curve_legend_prediction_lost(),
  },
  {
    marker: PREDICTION_ANNOTATION_STYLES[`${EventKind.PREDICTION_RESULT}_${BetResult.REFUND}`],
    label: () => t.stats_curve_legend_prediction_refund(),
  },
];
