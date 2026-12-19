import type { CampaignType } from "../bindings/CampaignType";
import type { TimedDropType } from "../bindings/TimedDropType";
import { t } from "../i18n/i18n.svelte";
import { matchesSearch } from "../search/search.utils";
import { KICK_CATEGORY_URL, KICK_SEARCH_URL } from "../../platform/platform.constants";
import { strong } from "../text.utils";
import { relativeTime } from "../time/time.utils";

export type RewardType = { campaign: CampaignType; drop: TimedDropType };

export const watchText = (duration: string): string =>
  t.reward_watch({ watchTime: strong(duration) });

export type PeriodsType = { current: number; required: number };

export const periodTotals = (item: PeriodsType): { current: number; required: number } => ({
  current: Math.min(item.current, item.required),
  required: item.required,
});

export const dropTotals = (drop: TimedDropType): { current: number; required: number } =>
  periodTotals({ current: drop.current_minutes, required: drop.required_minutes });

export const campaignEnd = (endsAt: string, now: number): string => {
  const time = strong(relativeTime(endsAt, now));

  return new Date(endsAt).getTime() > now
    ? t.dashboard_ends_in({ endsTime: time })
    : t.dashboard_ended_ago({ endedTime: time });
};

// ! The accented letters the core folds (`miner_kit::text::category_slug`), and
// only those: Kick's address of any other keeps its own letters out.
const FOLDED: ReadonlyArray<[RegExp, string]> = [
  [/[àáâãäåÀÁÂÃÄÅ]/g, "a"],
  [/[çÇ]/g, "c"],
  [/[èéêëÈÉÊË]/g, "e"],
  [/[ìíîïÌÍÎÏ]/g, "i"],
  [/[ñÑ]/g, "n"],
  [/[òóôõöøÒÓÔÕÖØ]/g, "o"],
  [/[ùúûüÙÚÛÜ]/g, "u"],
  [/[ýÿÝ]/g, "y"],
];

// ! Same rule as `miner_kit::text::category_slug` in the core.
const categorySlug = (name: string): string =>
  FOLDED.reduce((text, [accents, letter]) => text.replace(accents, letter), name)
    .replace(/['\u2019]/g, "")
    .replace(/[^A-Za-z0-9]+/g, "-")
    .toLowerCase()
    .replace(/^-+|-+$/g, "");

export const categoryUrl = (name: string, slug: string | undefined): string => {
  const path = slug || categorySlug(name);

  return path
    ? `${KICK_CATEGORY_URL}/${path}`
    : `${KICK_SEARCH_URL}?query=${encodeURIComponent(name)}`;
};

export const campaignHeading = (campaign: CampaignType): string => campaign.category.name;

export const campaignArtUrl = (campaign: CampaignType): string | undefined =>
  campaign.category.box_art_url;

export const campaignSubtitle = (campaign: CampaignType): string => campaign.name;

// ! The campaign's own picture, falling back to its category's: for the one place the campaign
// itself, not its category, is the heading (the account's currently-farmed card).
export const campaignOwnArt = (campaign: CampaignType): string | undefined =>
  campaign.image_url ?? campaign.category.box_art_url;

// ! Same rule as the engine's own: a campaign needs the publisher's game
// account linked when it carries a `connect_url`; Kick never hands this out
// on its own, unlike chat badges did on Twitch.
export const needsLink = (campaign: CampaignType): boolean => Boolean(campaign.connect_url);

export const campaignMatches = (campaign: CampaignType, needle: string): boolean =>
  !needle || matchesSearch(campaign.category.name, needle) || matchesSearch(campaign.name, needle);

// ! An inventory item matches by its own reward's name too, not only its campaign's.
export const rewardMatches = (item: RewardType, needle: string): boolean =>
  !needle || campaignMatches(item.campaign, needle) || matchesSearch(item.drop.name, needle);
