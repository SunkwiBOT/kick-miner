import type { AccountSnapshotType } from "../lib/bindings/AccountSnapshotType";
import type { CampaignProgressType } from "../lib/bindings/CampaignProgressType";
import type { CampaignType } from "../lib/bindings/CampaignType";
import type { CategoryEntryType } from "../lib/bindings/CategoryEntryType";
import type { DropStateType } from "../lib/bindings/DropStateType";
import type { TimedDropType } from "../lib/bindings/TimedDropType";
import { needsLink } from "../lib/catalogue/campaign.utils";
import { t } from "../lib/i18n/i18n.svelte";

// ! The page where Kick connects the game account a campaign asks for.
// ! Kick gives a campaign no picture of its own: its `image_url` is its category's.
export const campaignOwnImage: (campaign: CampaignType) => string | undefined = () => undefined;

export const campaignOwnChannelsText: (campaign: CampaignType) => string | undefined = () =>
  undefined;

export const campaignLinkUrl = (campaign: CampaignType): string | undefined => campaign.connect_url;

export const campaignProgress = (
  base: CampaignType,
  progress: CampaignProgressType,
): Partial<CampaignType> => ({ connect_url: progress.connect_url ?? base.connect_url });

export const dropProgress = (state: DropStateType): Partial<TimedDropType> => ({
  claimable: state.claimable,
});

// ! Kick's numeric category id is what the exclusion matches on alone; the name and picture are kept for the list.
export const campaignGame = (campaign: CampaignType): CategoryEntryType | null => ({
  id: campaign.category.id,
  name: campaign.category.name,
  box_art_url: campaign.category.box_art_url,
});

// ! Kick always says itself whether a game account is linked.
export const claimAskingLink: (account: AccountSnapshotType) => string | null = () => null;

export const campaignNeedsLink = needsLink;

export const campaignLinkRanked = needsLink;

// ! A pinned campaign is farmed whatever its row: what its missing link costs.
export const pinnedUnlinkedText = (): string => t.campaign_notice_unlinked_mining();
