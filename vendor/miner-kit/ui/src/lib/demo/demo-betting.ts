import type { BetLossType } from "../bindings/BetLossType";
import { BetTiming } from "../bindings/BetTiming";
import type { PredictionSettingsType } from "../bindings/PredictionSettingsType";
import { RuleShare } from "../bindings/RuleShare";
import { Strategy } from "../bindings/Strategy";
import type { StreamerSettingsType } from "../bindings/StreamerSettingsType";
import type { VirtualResultType } from "../bindings/VirtualResultType";
import type { VirtualStrategyType } from "../bindings/VirtualStrategyType";
import { activeValue } from "../accounts/predictions.utils";

export const DEMO_BET_OPTIONS = {
  min_elapsed_seconds: 60,
  outcome_title: "",
  title_filter: "",
  rules: [],
};

const LOSS_LIMIT = 100_000;

const LOST = LOSS_LIMIT;

const UNDERDOG = "demo-underdog";

const FAVOURITE = "demo-favourite";

const PLAYED: Record<string, Omit<VirtualResultType, "strategy_id">> = {
  [UNDERDOG]: {
    balance: 131_400,
    bets: 46,
    won: 9,
    lost: 37,
    refunded: 1,
    open: 0,
    staked: 214_000,
    net: 31_400,
    drawdown: 18_600,
    drawdown_percent: 15.2,
  },
  [FAVOURITE]: {
    balance: 88_250,
    bets: 52,
    won: 33,
    lost: 19,
    refunded: 1,
    open: 0,
    staked: 391_000,
    net: -11_750,
    drawdown: 27_900,
    drawdown_percent: 24.6,
  },
};

// ! The channel the demo bets on: its loss limit reached, two strategies beside it.
export const demoBetting = (
  predictions: PredictionSettingsType,
): { predictions: PredictionSettingsType; virtual_strategies: VirtualStrategyType[] } => ({
  predictions: { ...predictions, enabled: true, loss_limit: LOSS_LIMIT },
  virtual_strategies: [
    {
      id: UNDERDOG,
      name: "5.00x",
      balance: 100_000,
      predictions: {
        ...predictions,
        enabled: true,
        strategy: Strategy.RULES,
        timing: BetTiming.WHEN_READY,
        min_elapsed_seconds: 60,
        min_odds: 5,
        rules: [
          { when: RuleShare.AT_MOST, share: 10, stake: 0.5, max_points: 5_000, chance: 30 },
          { when: RuleShare.AT_MOST, share: 25, stake: 1, max_points: 10_000 },
        ],
      },
    },
    {
      id: FAVOURITE,
      name: "10%",
      balance: 100_000,
      predictions: { ...predictions, enabled: true, strategy: Strategy.PERCENTAGE },
    },
  ],
});

const resumed = new Set<string>();
const restarted = new Set<string>();

const keyOf = (accountId: string, login: string): string => `${accountId}:${login}`;

export const demoResumeBetting = (accountId: string, login: string): void => {
  resumed.add(keyOf(accountId, login));
};

export const demoRestartStrategy = (strategyId: string): void => {
  restarted.add(strategyId);
};

export const demoBettingView = (
  accountId: string,
  streamer: StreamerSettingsType | undefined,
): { bet_loss?: BetLossType; virtual_results: VirtualResultType[] } => {
  const limit = streamer ? activeValue(streamer.predictions, "loss_limit") : null;
  const stopped =
    streamer !== undefined && limit !== null && !resumed.has(keyOf(accountId, streamer.login));

  return {
    bet_loss: stopped
      ? { lost: LOST, stopped_at: LOST >= limit ? new Date().toISOString() : undefined }
      : undefined,
    virtual_results: (streamer?.virtual_strategies ?? []).map((strategy) => ({
      strategy_id: strategy.id,
      ...((restarted.has(strategy.id) ? undefined : PLAYED[strategy.id]) ?? {
        balance: strategy.balance,
        bets: 0,
        won: 0,
        lost: 0,
        refunded: 0,
        open: 0,
        staked: 0,
        net: 0,
        drawdown: 0,
        drawdown_percent: 0,
      }),
    })),
  };
};
