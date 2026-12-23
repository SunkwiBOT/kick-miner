import { SvelteMap } from "svelte/reactivity";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";

// ! Kept outside the rows: a long list only draws the rows near its view, and one scrolled away
// and back must find the user's choice again.
const chosen = new SvelteMap<string, boolean>();
const farmed = new SvelteMap<string, string>();

const foldKey = (accountId: string, campaignId: string): string => `${accountId}/${campaignId}`;

const farmedNow = (account: AccountSnapshotType): string | undefined =>
  account.slots.find((slot) => slot.drop)?.drop?.campaign_id;

// ! The last campaign farmed stays unfolded until the farm takes another one: a slot empty between
// two streams folds nothing.
export const followFarm = (account: AccountSnapshotType): void => {
  const campaignId = farmedNow(account);

  if (campaignId !== undefined && farmed.get(account.id) !== campaignId) {
    farmed.set(account.id, campaignId);
  }
};

export const rewardsUnfolded = (account: AccountSnapshotType, campaignId: string): boolean =>
  chosen.get(foldKey(account.id, campaignId)) ??
  (farmedNow(account) ?? farmed.get(account.id)) === campaignId;

export const setRewardsUnfolded = (
  account: AccountSnapshotType,
  campaignId: string,
  unfolded: boolean,
): void => {
  chosen.set(foldKey(account.id, campaignId), unfolded);
};
