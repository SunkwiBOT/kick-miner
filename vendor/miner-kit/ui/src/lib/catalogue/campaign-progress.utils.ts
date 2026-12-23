import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { CampaignType } from "../bindings/CampaignType";
import { QueueBlock } from "../bindings/QueueBlock";
import type { TimedDropType } from "../bindings/TimedDropType";
import { subsRequiredOf } from "../accounts/drops.utils";
import { campaignIgnored, ignoredRewardIds } from "../accounts/exclusions.utils";
import { campaignOf } from "./catalogue.svelte";
import {
  dropClaimable,
  dropDone,
  dropMinable,
  dropNeedsSub,
  dropOwned,
  dropRepeats,
  dropSubsCounted,
  dropSubsRequired,
} from "../../platform/drops";
import { number } from "../format.utils";
import { t } from "../i18n/i18n.svelte";
import { strong } from "../text.utils";
import { dropTotals } from "./campaign.utils";
import { ProgressState, type AccountProgressType } from "./progress.constants";

export type CampaignProgressType = AccountProgressType & {
  ready: string[];
  linked: boolean | undefined;
};

export const minesCampaign = (account: AccountSnapshotType, id: string): boolean =>
  account.slots.some((slot) => slot.drop?.campaign_id === id);

export const minesDrop = (account: AccountSnapshotType, id: string): boolean =>
  account.slots.some((slot) => slot.drop?.drop_id === id);

// ! The reward a campaign's bar names as in progress: the one a slot farms, or the first not done,
// or the last once all are; none for a campaign without a counted reward.
export const currentReward = (
  account: AccountSnapshotType,
  rewards: readonly TimedDropType[],
): TimedDropType | undefined =>
  rewards.find((drop) => minesDrop(account, drop.id)) ??
  rewards.find((drop) => {
    const totals = dropTotals(drop);

    return totals.current < totals.required;
  }) ??
  rewards.at(-1);

// ! The rewards a campaign's bars show, the shortest first; an ignored one is left out.
export const shownRewards = (
  account: AccountSnapshotType,
  campaign: CampaignType,
): TimedDropType[] => {
  const ignored = ignoredRewardIds(account.settings.exclusions);

  return campaign.drops
    .filter((drop) => !ignored.includes(drop.id))
    .toSorted((a, b) => a.required_minutes - b.required_minutes);
};

export type RewardCountType = { current: number; required: number; label: string | undefined };

// ! What a reward's own bar counts: its minutes, or its subscriptions (`label`) when watching never
// earns it. The platform may forget the count of a reward already claimed: it stays full.
export const rewardCount = (drop: TimedDropType): RewardCountType => {
  const subs = dropSubsRequired(drop);

  if (drop.required_minutes > 0 || subs === 0) {
    const { current, required } = dropTotals(drop);

    return { current: Math.min(current, required), required, label: undefined };
  }

  const current = dropDone(drop) ? subs : Math.min(dropSubsCounted(drop), subs);

  return {
    current,
    required: subs,
    label: t.milestone_progress({
      current: strong(number(current)),
      required: strong(number(subs)),
    }),
  };
};

export const rewardDone = (drop: TimedDropType): boolean => {
  const { current, required } = rewardCount(drop);

  return required > 0 && current >= required;
};

// ! What the campaign's whole bar counts: a reward taking a subscription is never earned by watching.
export const countedRewards = (rewards: readonly TimedDropType[]): TimedDropType[] =>
  rewards.filter((drop) => !dropNeedsSub(drop));

// ! `claimed` holds the claims made here: the platform's inventory counts them a moment later.
export const campaignProgress = (
  account: AccountSnapshotType,
  id: string,
  claimed: string[],
): CampaignProgressType => {
  const campaign = campaignOf(account, id);

  if (!campaign) {
    return {
      account,
      state: ProgressState.NOT_OFFERED,
      current: 0,
      required: 0,
      minable: false,
      subsRequired: 0,
      ready: [],
      linked: undefined,
      setAsideUntil: null,
    };
  }

  const exclusions = account.settings.exclusions;
  const ignoredRewards = ignoredRewardIds(exclusions);
  const queued = account.queue.find((item) => item.campaign_id === id);
  const done = (drop: TimedDropType): boolean =>
    dropDone(drop) ||
    (!dropRepeats(drop) && drop.instance_id !== undefined && claimed.includes(drop.instance_id));
  const open = campaign.drops.filter((drop) => !done(drop) && !dropOwned(drop));
  const wanted = open.filter((drop) => !ignoredRewards.includes(drop.id));
  const totals = campaign.drops
    .filter((drop) => !dropNeedsSub(drop) && !dropOwned(drop) && !ignoredRewards.includes(drop.id))
    .map(dropTotals);
  const current = totals.reduce((sum, item) => sum + item.current, 0);
  const waiting = campaign.drops.flatMap((drop) =>
    dropClaimable(drop) && drop.instance_id && !claimed.includes(drop.instance_id)
      ? [drop.instance_id]
      : [],
  );

  const state = (): ProgressState => {
    if (waiting.length > 0) {
      return ProgressState.CLAIMABLE;
    }

    if (open.length === 0) {
      return campaign.drops.some(done) ? ProgressState.CLAIMED : ProgressState.OWNED;
    }

    if (campaignIgnored(exclusions, id) || wanted.length === 0) {
      return ProgressState.IGNORED;
    }

    if (queued?.blocked === QueueBlock.SET_ASIDE) {
      return ProgressState.SET_ASIDE;
    }

    if (minesCampaign(account, id)) {
      return ProgressState.MINING;
    }

    return campaign.in_inventory || current > 0
      ? ProgressState.IN_PROGRESS
      : ProgressState.NOT_STARTED;
  };

  return {
    account,
    state: state(),
    current,
    required: totals.reduce((sum, item) => sum + item.required, 0),
    minable: open.some((drop) => !dropClaimable(drop) && dropMinable(drop, account)),
    subsRequired: wanted.every(dropNeedsSub) ? subsRequiredOf(wanted) : 0,
    ready: waiting,
    linked: campaign.linked,
    setAsideUntil: queued?.set_aside_until ?? null,
  };
};
