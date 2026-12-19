import { campaignGame } from "../../platform/campaigns";
import { CAMPAIGN_PAGE_SIDES } from "../../platform/exclusions";
import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { CampaignType } from "../bindings/CampaignType";
import type { CategoryEntryType } from "../bindings/CategoryEntryType";
import { sameCategory } from "../catalogue/categories.utils";
import { IgnoredKind } from "../bindings/IgnoredKind";
import type { IgnoredType } from "./drops.utils";
import { addCategory, categoryExcludedOn, sidesWith } from "./exclusions.utils";

export type CampaignGameType = { campaignId: string; game: CategoryEntryType };

export const campaignGameOf = (campaign: CampaignType): CampaignGameType | null => {
  const game = campaignGame(campaign);

  return game ? { campaignId: campaign.id, game } : null;
};

export const ignoredGames = (items: IgnoredType[]): CampaignGameType[] =>
  items.flatMap((item) =>
    !item.drop && item.campaign ? (campaignGameOf(item.campaign) ?? []) : [],
  );

export const distinctGames = (games: CategoryEntryType[]): CategoryEntryType[] =>
  games.filter((game, index) => games.findIndex((other) => sameCategory(other, game)) === index);

// ! A game is out of the « Drops & badges » pages once every side they farm it on leaves it out.
export const gameExcludedIn = (settings: AccountSettingsType, game: CategoryEntryType): boolean =>
  CAMPAIGN_PAGE_SIDES.every((side) => categoryExcludedOn(settings, game, side));

// ! The game takes the place of each campaign's own ignore: one rule that also skips the game's next campaigns.
export const excludeGamesIn = (settings: AccountSettingsType, games: CampaignGameType[]): void => {
  const campaignIds = new Set(games.map((item) => item.campaignId));

  for (const game of distinctGames(games.map((item) => item.game))) {
    addCategory(settings.exclusions, game, sidesWith(CAMPAIGN_PAGE_SIDES));
  }

  settings.exclusions.ignored = settings.exclusions.ignored.filter(
    (entry) => entry.kind !== IgnoredKind.CAMPAIGN || !campaignIds.has(entry.id),
  );
  settings.farm.campaign_order = settings.farm.campaign_order.filter((id) => !campaignIds.has(id));
};
