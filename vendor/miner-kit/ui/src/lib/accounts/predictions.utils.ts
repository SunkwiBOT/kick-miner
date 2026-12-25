import type { BetFilterType } from "../bindings/BetFilterType";
import { FilterBy } from "../bindings/FilterBy";
import type { PredictionSettingsType } from "../bindings/PredictionSettingsType";
import type { StreamerSettingsType } from "../bindings/StreamerSettingsType";
import { Strategy } from "../bindings/Strategy";
import { t } from "../i18n/i18n.svelte";
import { plainText } from "../text.utils";
import { PredictionOption } from "./predictions.constants";

export type OptionValueType = boolean | number | string | null;

// ! How an app reads and copies one of a streamer's options, for the group edit.
export type OptionAccessType = {
  read: (streamer: StreamerSettingsType) => OptionValueType;
  copy: (from: StreamerSettingsType, to: StreamerSettingsType) => void;
};

// ! A value and its switch are two settings (`PredictionSettings::active_*`): off, the value stays and
// nothing reads it.
export const VALUE_SWITCHES = {
  filter: "filter_enabled",
  min_odds: "min_odds_enabled",
  loss_limit: "loss_limit_enabled",
} as const;

type SwitchedKey = keyof typeof VALUE_SWITCHES;

export const activeValue = <K extends SwitchedKey>(
  predictions: PredictionSettingsType,
  key: K,
): NonNullable<PredictionSettingsType[K]> | null =>
  predictions[VALUE_SWITCHES[key]] === false ? null : (predictions[key] ?? null);

// ! Turned on for the first time, it starts from `fallback`.
export const switchValue = <K extends SwitchedKey>(
  predictions: PredictionSettingsType,
  key: K,
  on: boolean,
  fallback: NonNullable<PredictionSettingsType[K]>,
): void => {
  if (on) {
    predictions[key] ??= fallback;
  }

  predictions[VALUE_SWITCHES[key]] = on ? undefined : false;
};

// ! A channel whose bets its loss limit stopped, and the account that turns them back on.
export type BettingStopType = { accountId: string; lost: number; limit: number };

type BetFieldType = keyof Omit<
  PredictionSettingsType,
  "rules" | SwitchedKey | (typeof VALUE_SWITCHES)[SwitchedKey]
>;

const bet = <K extends BetFieldType>(key: K): OptionAccessType => ({
  read: (streamer) => streamer.predictions[key],
  copy: (from, to) => {
    to.predictions[key] = from.predictions[key];
  },
});

const switched = <K extends "min_odds" | "loss_limit">(key: K): OptionAccessType => ({
  read: (streamer) => activeValue(streamer.predictions, key),
  copy: (from, to) => {
    to.predictions[key] = from.predictions[key];
    to.predictions[VALUE_SWITCHES[key]] = from.predictions[VALUE_SWITCHES[key]];
  },
});

const condition = <K extends keyof BetFilterType>(key: K): OptionAccessType => ({
  read: (streamer) => activeValue(streamer.predictions, "filter")?.[key] ?? null,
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
    read: (streamer) => activeValue(streamer.predictions, "filter") !== null,
    copy: (from, to) => {
      const source = from.predictions.filter;

      to.predictions.filter = source ? { ...source } : undefined;
      to.predictions.filter_enabled = from.predictions.filter_enabled;
    },
  },
  [PredictionOption.FILTER_BY]: condition("by"),
  [PredictionOption.FILTER_OP]: condition("op"),
  [PredictionOption.FILTER_VALUE]: condition("value"),
  [PredictionOption.MIN_ELAPSED]: bet("min_elapsed_seconds"),
  [PredictionOption.OUTCOME_TITLE]: bet("outcome_title"),
  [PredictionOption.TITLE_FILTER]: bet("title_filter"),
  [PredictionOption.RULES]: {
    read: (streamer) => JSON.stringify(streamer.predictions.rules),
    copy: (from, to) => {
      to.predictions.rules = from.predictions.rules.map((rule) => ({ ...rule }));
    },
  },
  [PredictionOption.MIN_ODDS]: switched("min_odds"),
  [PredictionOption.LOSS_LIMIT]: switched("loss_limit"),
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
  [Strategy.NUMBER1]: () => plainText(t.strategy_number_1()),
  [Strategy.NUMBER2]: () => plainText(t.strategy_number_2()),
  [Strategy.NUMBER3]: () => plainText(t.strategy_number_3()),
  [Strategy.NUMBER4]: () => plainText(t.strategy_number_4()),
  [Strategy.OUTCOME_TITLE]: () => t.strategy_outcome_title(),
  [Strategy.RULES]: () => t.strategy_rules(),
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
