// ! Maps the demo's catalogue (`demo-catalogue.ts`: a host page's cached copy, else the committed
// fixture of the public `/api/kick/drops`) into the campaigns running right now. A host page's
// copy names Kick's slug `kickSlug`, the public answer `slug`. Used only in demo mode; an
// unexpected shape throws, and the caller keeps the campaigns it already shows.
import { BenefitKind } from "../bindings/BenefitKind";
import type { BenefitType } from "../bindings/BenefitType";
import type { CampaignType } from "../bindings/CampaignType";
import { CampaignStatus } from "../bindings/CampaignStatus";
import type { CategoryType } from "../bindings/CategoryType";
import type { ChannelType } from "../bindings/ChannelType";
import type { TimedDropType } from "../bindings/TimedDropType";
import type { DemoCatalogueType } from "./demo-catalogue";

type RawRewardType = {
  id: string;
  imageUrl: string;
  kind: string | null;
  name: string;
  requiredMinutes: number;
};

type RawChannelType = { displayName: string; slug: string };

type RawLiveChannelType = RawChannelType & { profileImageUrl: string; viewers: number };

type RawCampaignType = {
  channels: RawChannelType[] | null;
  connectUrl: string | null;
  endAt: string;
  firstSeenAt: string | null;
  id: string;
  liveChannels: RawLiveChannelType[];
  name: string;
  organization: string | null;
  rewards: RawRewardType[];
  startAt: string;
};

type RawCategoryType = {
  campaigns: RawCampaignType[];
  id: string;
  imageUrl: string;
  kickSlug?: string;
  name: string;
  slug: string;
};

type RawKickDropsResponseType = { categories: RawCategoryType[] };

const statusOf = (startAt: string, endAt: string, now: number): CampaignStatus => {
  if (new Date(endAt).getTime() <= now) {
    return CampaignStatus.EXPIRED;
  }

  return new Date(startAt).getTime() > now ? CampaignStatus.UPCOMING : CampaignStatus.ACTIVE;
};

// ! The public answer's reward kinds, the same three values as this app's `BenefitKind`.
const BENEFIT_KINDS: Record<string, BenefitKind> = {
  BADGE: BenefitKind.BADGE,
  EMOTE: BenefitKind.EMOTE,
  IN_GAME_ITEM: BenefitKind.IN_GAME_ITEM,
};

// ! The public answer gives a reward's picture as a bare path on Kick's CDN, as the miner reads it
// (`KICK_CDN_HOST` in `miner-core/src/drops_api.rs`); a host page's copy may already be absolute.
const KICK_REWARD_CDN = "https://ext.cdn.kick.com/";

const mapBenefit = (reward: RawRewardType): BenefitType => ({
  id: reward.id,
  name: reward.name,
  kind: reward.kind ? BENEFIT_KINDS[reward.kind] : undefined,
  image_url: reward.imageUrl ? new URL(reward.imageUrl, KICK_REWARD_CDN).toString() : undefined,
});

const mapDrop = (reward: RawRewardType): TimedDropType => ({
  id: reward.id,
  name: reward.name,
  starts_at: "",
  ends_at: "",
  required_minutes: reward.requiredMinutes,
  current_minutes: 0,
  claimed: false,
  claimable: false,
  preconditions_met: true,
  benefits: [mapBenefit(reward)],
});

const mapLiveChannelFull = (channel: RawLiveChannelType, category: CategoryType): ChannelType => ({
  id: channel.slug,
  login: channel.slug,
  display_name: channel.displayName,
  avatar_url: channel.profileImageUrl || undefined,
  live: true,
  viewers: channel.viewers,
  category,
});

const mapCampaign = (
  campaign: RawCampaignType,
  category: CategoryType,
  now: number,
): CampaignType => ({
  id: campaign.id,
  name: campaign.name,
  category,
  categories: [category],
  status: statusOf(campaign.startAt, campaign.endAt, now),
  linked: false,
  connect_url: campaign.connectUrl || undefined,
  image_url: category.box_art_url,
  starts_at: campaign.startAt,
  ends_at: campaign.endAt,
  allowed_channels: (campaign.channels ?? []).map((channel) => channel.slug),
  live_channels: campaign.liveChannels.map((channel) => mapLiveChannelFull(channel, category)),
  drops: campaign.rewards.map(mapDrop),
  in_inventory: false,
});

// ! `now`: skips an already-ended campaign a stale cache might still list.
export const liveCampaigns = (catalogue: DemoCatalogueType, now: number): CampaignType[] => {
  const response = catalogue.drops as RawKickDropsResponseType | undefined;

  if (!response || !Array.isArray(response.categories)) {
    throw new Error("no Kick Drops catalogue");
  }

  const campaigns = response.categories.flatMap((rawCategory) => {
    const category: CategoryType = {
      id: rawCategory.id,
      name: rawCategory.name,
      slug: rawCategory.kickSlug ?? rawCategory.slug,
      box_art_url: rawCategory.imageUrl || undefined,
    };

    return rawCategory.campaigns
      .filter((campaign) => new Date(campaign.endAt).getTime() > now)
      .map((campaign) => mapCampaign(campaign, category, now));
  });

  if (campaigns.length === 0) {
    throw new Error("no running Kick Drops campaign");
  }

  return campaigns;
};
