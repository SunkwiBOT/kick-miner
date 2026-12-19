import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { CampaignType } from "../bindings/CampaignType";
import type { QueueItemType } from "../bindings/QueueItemType";
import { dropTotals } from "../catalogue/campaign.utils";
import { dropNeedsSub } from "../../platform/drops";
import { campaignOf } from "../catalogue/catalogue.svelte";
import { percent } from "../format.utils";
import { ignoredRewardIds } from "./exclusions.utils";

export type IgnoredType = {
  id: string;
  name: string;
  drop: boolean;
  campaign: CampaignType | null;
};

export const queueProgress = (account: AccountSnapshotType, id: string): number => {
  const excluded = ignoredRewardIds(account.settings.exclusions);
  const totals = (campaignOf(account, id)?.drops ?? [])
    .filter((d) => !dropNeedsSub(d) && !excluded.includes(d.id))
    .map(dropTotals);
  const required = totals.reduce((sum, d) => sum + d.required, 0);
  const done = totals.reduce((sum, d) => sum + d.current, 0);

  return percent(done, required);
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
