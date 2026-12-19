import { BetResult } from "../../lib/bindings/BetResult";
import { EventKind } from "../../lib/bindings/EventKind";
import { IconName } from "../../lib/icons.constants";
import type { StatsCurveMarkerType } from "./stats.types";

export type PredictionAnnotationKindType =
  EventKind.PREDICTION_PLACED | `${EventKind.PREDICTION_RESULT}_${BetResult}`;

// ! Shared with every platform that places bets: icons reused from the Journal's own per-kind
// icons (`EVENT_ICONS`), so the curve's markers stay consistent with the rest of the app; only the
// prediction result splits further by `bet_result`, which the Journal does not need to since its
// badge text already states win/lose/refund. `text` colors the icon (it draws with
// `currentColor`); `bg` fills the marker's backing dot on the chart.
export const PREDICTION_ANNOTATION_STYLES: Record<
  PredictionAnnotationKindType,
  StatsCurveMarkerType
> = {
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
