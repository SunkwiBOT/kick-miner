import { finishedCampaigns } from "../accounts/campaign-groups.utils";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { CampaignStatus } from "../bindings/CampaignStatus";
import type { CampaignType } from "../bindings/CampaignType";
import { campaignsOf } from "./catalogue.svelte";
import { CampaignFilter } from "./timeline.constants";
import { runningCampaigns } from "./timeline.utils";

export const upcomingCampaigns = (campaigns: CampaignType[], now: number): CampaignType[] =>
  campaigns.filter(
    (c) => c.status === CampaignStatus.UPCOMING && new Date(c.ends_at).getTime() > now,
  );

// ! Every campaign at least one account has claimed all of, the catalogue's copy first: one that
// ended lives only in the accounts' own lists.
export const claimedCampaigns = (
  campaigns: CampaignType[],
  accounts: readonly AccountSnapshotType[],
): CampaignType[] => {
  const listed = new Map(campaigns.map((campaign) => [campaign.id, campaign]));
  const claimed = new Map<string, CampaignType>();

  for (const account of accounts) {
    for (const entry of finishedCampaigns(account, campaignsOf(account))) {
      claimed.set(entry.campaign.id, listed.get(entry.campaign.id) ?? entry.campaign);
    }
  }

  return [...claimed.values()];
};

// ! Each filter of the Drops page and its campaigns, the counts its segments show.
export const filteredCampaigns = (
  campaigns: CampaignType[],
  accounts: readonly AccountSnapshotType[],
  now: number,
): Record<CampaignFilter, CampaignType[]> => {
  const running = runningCampaigns(campaigns, now);
  const upcoming = upcomingCampaigns(campaigns, now);

  return {
    [CampaignFilter.RUNNING]: running,
    [CampaignFilter.UPCOMING]: upcoming,
    [CampaignFilter.CLAIMED]: claimedCampaigns(campaigns, accounts),
    [CampaignFilter.ALL]: [...running, ...upcoming],
  };
};
