import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { CampaignType } from "../bindings/CampaignType";
import type { QueueItemType } from "../bindings/QueueItemType";
import type { TimedDropType } from "../bindings/TimedDropType";
import { dropNeedsSub, dropSubsRequired } from "../../platform/drops";
import { campaignOf } from "../catalogue/catalogue.svelte";

export type IgnoredType = {
  id: string;
  name: string;
  drop: boolean;
  campaign: CampaignType | null;
};

// ! What the first of these rewards waiting for a subscription asks: the fewest subscriptions, 0
// when none waits for one.
export const subsRequiredOf = (drops: readonly TimedDropType[]): number => {
  const counts = drops.filter(dropNeedsSub).map(dropSubsRequired);

  return counts.length > 0 ? Math.min(...counts) : 0;
};

// ! `known` is the name the caller holds without the catalogue (a queued campaign's own); with
// none, the toast says the campaign cannot be found, never its id.
export const ignoredCampaign = (
  account: AccountSnapshotType,
  id: string,
  known = "",
): IgnoredType => {
  const c = campaignOf(account, id);

  return { id, name: c?.name ?? known, drop: false, campaign: c ?? null };
};

export type QueuedViewType = { heading: string; subtitle: string; art: string | undefined };

// ! A queued campaign the dashboard's copy of the catalogue does not hold (not read yet, or gone):
// its row reads the name and game the core queued it with, laid out as `campaignHeading` does.
export const queuedView = (item: QueueItemType): QueuedViewType => ({
  heading: item.category.name || item.name,
  subtitle: item.category.name ? item.name : "",
  art: item.category.box_art_url,
});
