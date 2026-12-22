import { percent } from "../format.utils";

export type RewardTotalsType = { current: number; required: number };

// ! A campaign's whole progress, in percent: a reward counts toward it up to its own requirement
// only, one watched past it never filling another's share.
export const campaignShare = (rewards: readonly RewardTotalsType[]): number => {
  const required = rewards.reduce((sum, reward) => sum + Math.max(reward.required, 0), 0);

  if (required === 0) {
    return 0;
  }

  const current = rewards.reduce(
    (sum, reward) => sum + Math.min(Math.max(reward.current, 0), Math.max(reward.required, 0)),
    0,
  );

  return percent(current, required);
};
