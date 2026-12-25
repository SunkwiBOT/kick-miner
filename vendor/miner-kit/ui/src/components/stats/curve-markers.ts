import { BetResult } from "../../lib/bindings/BetResult";
import { EventKind } from "../../lib/bindings/EventKind";
import type { MinerEventType } from "../../lib/bindings/MinerEventType";
import { t } from "../../lib/i18n/i18n.svelte";
import { IconName } from "../../lib/icons.constants";
import { PLATFORM_CURVE_LEGEND, PLATFORM_CURVE_MARKERS } from "../../platform/stats";
import type { StatsCurveLegendEntryType, StatsCurveMarkerType } from "./stats.types";

type PredictionAnnotationKindType =
  EventKind.PREDICTION_PLACED | `${EventKind.PREDICTION_RESULT}_${BetResult}`;

// ! Icons reused from the Journal's own per-kind icons (`EVENT_ICONS`), so the curve's markers
// stay consistent with the rest of the app; only the prediction result splits further by
// `bet_result`, which the Journal does not need to since its badge text already states
// win/lose/refund. `text` colors the icon (it draws with `currentColor`); `bg` fills the marker's
// backing dot on the chart.
const PREDICTION_ANNOTATION_STYLES: Record<PredictionAnnotationKindType, StatsCurveMarkerType> = {
  [EventKind.PREDICTION_PLACED]: {
    icon: IconName.TARGET,
    text: "text-muted-foreground",
    bg: "fill-muted-foreground",
  },
  [`${EventKind.PREDICTION_RESULT}_${BetResult.WIN}`]: {
    icon: IconName.TROPHY,
    text: "text-success-emphasis",
    bg: "fill-success-emphasis",
  },
  [`${EventKind.PREDICTION_RESULT}_${BetResult.LOSE}`]: {
    icon: IconName.X,
    text: "text-destructive",
    bg: "fill-destructive",
  },
  [`${EventKind.PREDICTION_RESULT}_${BetResult.REFUND}`]: {
    icon: IconName.REFRESH,
    text: "text-muted-foreground",
    bg: "fill-muted-foreground",
  },
};

// ! A prediction's result splits further by `bet_result`, and a bet whose result never came counts
// as lost; every other marked kind is the platform's own, with one marker each.
export const curveMarker = (event: MinerEventType): StatsCurveMarkerType | null => {
  if (event.kind === EventKind.PREDICTION_RESULT) {
    return PREDICTION_ANNOTATION_STYLES[
      `${EventKind.PREDICTION_RESULT}_${event.context.bet_result ?? BetResult.LOSE}`
    ];
  }

  if (event.kind === EventKind.PREDICTION_PLACED) {
    return PREDICTION_ANNOTATION_STYLES[EventKind.PREDICTION_PLACED];
  }

  return PLATFORM_CURVE_MARKERS[event.kind] ?? null;
};

// ! The platform's own markers first, then the predictions'.
export const CURVE_LEGEND: StatsCurveLegendEntryType[] = [
  ...PLATFORM_CURVE_LEGEND,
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
