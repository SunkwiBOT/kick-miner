import { FilterOp } from "../bindings/FilterOp";

// ! The bet options of a streamer, part of each app's `StreamerOption`: the
// group edit marks one mixed and copies it by these names.
export enum PredictionOption {
  PREDICTIONS = "PREDICTIONS",
  STRATEGY = "STRATEGY",
  TIMING = "TIMING",
  PERCENTAGE = "PERCENTAGE",
  MAX_POINTS = "MAX_POINTS",
  MIN_POINTS = "MIN_POINTS",
  DELAY_SECONDS = "DELAY_SECONDS",
  TIMING_PERCENT = "TIMING_PERCENT",
  PERCENTAGE_GAP = "PERCENTAGE_GAP",
  MIN_BETTORS = "MIN_BETTORS",
  STEALTH = "STEALTH",
  FILTER = "FILTER",
  FILTER_BY = "FILTER_BY",
  FILTER_OP = "FILTER_OP",
  FILTER_VALUE = "FILTER_VALUE",
  MIN_ELAPSED = "MIN_ELAPSED",
  OUTCOME_TITLE = "OUTCOME_TITLE",
  TITLE_FILTER = "TITLE_FILTER",
  RULES = "RULES",
  MIN_ODDS = "MIN_ODDS",
  LOSS_LIMIT = "LOSS_LIMIT",
}

export const FILTER_OP_SYMBOLS: Record<FilterOp, string> = {
  [FilterOp.GT]: ">",
  [FilterOp.GTE]: "≥",
  [FilterOp.LT]: "<",
  [FilterOp.LTE]: "≤",
};

export const U32_MAX = 4_294_967_295;
