import type { BetFilterType } from "../bindings/BetFilterType";
import { FilterBy } from "../bindings/FilterBy";
import type { PredictionSettingsType } from "../bindings/PredictionSettingsType";
import type { StreamerSettingsType } from "../bindings/StreamerSettingsType";
import { Strategy } from "../bindings/Strategy";
import { t } from "../i18n/i18n.svelte";
import { PredictionOption } from "./predictions.constants";

export type OptionValueType = boolean | number | string | null;

// ! How an app reads and copies one of a streamer's options, for the group edit.
export type OptionAccessType = {
  read: (streamer: StreamerSettingsType) => OptionValueType;
  copy: (from: StreamerSettingsType, to: StreamerSettingsType) => void;
};

type BetFieldType = keyof Omit<PredictionSettingsType, "filter">;

const bet = <K extends BetFieldType>(key: K): OptionAccessType => ({
  read: (streamer) => streamer.predictions[key],
  copy: (from, to) => {
    to.predictions[key] = from.predictions[key];
  },
});

const condition = <K extends keyof BetFilterType>(key: K): OptionAccessType => ({
  read: (streamer) => streamer.predictions.filter?.[key] ?? null,
  copy: (from, to) => {
    const source = from.predictions.filter;
    const target = to.predictions.filter;

    if (source && target) {
      target[key] = source[key];
    }
  },
});

export const PREDICTION_OPTIONS: Record<PredictionOption, OptionAccessType> = {
  [PredictionOption.PREDICTIONS]: bet("enabled"),
  [PredictionOption.STRATEGY]: bet("strategy"),
  [PredictionOption.TIMING]: bet("timing"),
  [PredictionOption.PERCENTAGE]: bet("percentage"),
  [PredictionOption.MAX_POINTS]: bet("max_points"),
  [PredictionOption.MIN_POINTS]: bet("min_points"),
  [PredictionOption.DELAY_SECONDS]: bet("delay_seconds"),
  [PredictionOption.TIMING_PERCENT]: bet("timing_percent"),
  [PredictionOption.PERCENTAGE_GAP]: bet("percentage_gap"),
  [PredictionOption.MIN_BETTORS]: bet("min_bettors"),
  [PredictionOption.STEALTH]: bet("stealth"),
  [PredictionOption.FILTER]: {
    read: (streamer) => Boolean(streamer.predictions.filter),
    copy: (from, to) => {
      const source = from.predictions.filter;

      to.predictions.filter = source ? { ...source } : undefined;
    },
  },
  [PredictionOption.FILTER_BY]: condition("by"),
  [PredictionOption.FILTER_OP]: condition("op"),
  [PredictionOption.FILTER_VALUE]: condition("value"),
};

// ! An option whose own value is only the switch of these: copied with it.
export const PREDICTION_OPTION_PARTS: Partial<Record<PredictionOption, PredictionOption[]>> = {
  [PredictionOption.FILTER]: [
    PredictionOption.FILTER_BY,
    PredictionOption.FILTER_OP,
    PredictionOption.FILTER_VALUE,
  ],
};

export const STRATEGY_LABELS: Record<Strategy, () => string> = {
  [Strategy.SMART]: () => t.strategy_smart(),
  [Strategy.MOST_VOTED]: () => t.strategy_most_voted(),
  [Strategy.HIGH_ODDS]: () => t.strategy_high_odds(),
  [Strategy.PERCENTAGE]: () => t.strategy_percentage(),
  [Strategy.SMART_MONEY]: () => t.strategy_smart_money(),
  [Strategy.NUMBER1]: () => t.strategy_number_1(),
  [Strategy.NUMBER2]: () => t.strategy_number_2(),
  [Strategy.NUMBER3]: () => t.strategy_number_3(),
  [Strategy.NUMBER4]: () => t.strategy_number_4(),
};

export const FILTER_BY_LABELS: Record<FilterBy, () => string> = {
  [FilterBy.ODDS]: () => t.filter_by_odds(),
  [FilterBy.ODDS_PERCENTAGE]: () => t.filter_by_odds_percentage(),
  [FilterBy.PERCENTAGE_USERS]: () => t.filter_by_percentage_users(),
  [FilterBy.TOTAL_USERS]: () => t.filter_by_total_users(),
  [FilterBy.TOTAL_POINTS]: () => t.filter_by_total_points(),
  [FilterBy.DECISION_USERS]: () => t.filter_by_decision_users(),
  [FilterBy.DECISION_POINTS]: () => t.filter_by_decision_points(),
};
