import type { CampaignType } from "../bindings/CampaignType";
import { closePlatformSheets } from "../../platform/sheets";
import { app } from "./app.svelte";

// ! One sheet at a time: opening one closes the other, never a second sheet on top.
export const openCampaignSheet = (campaign: CampaignType, accountId: string | null): void => {
  closePlatformSheets();
  app.campaignSheet = { key: campaign.id, accountId, dropId: null };
};

// ! A reward's row opens its campaign's sheet on that reward.
export const openRewardSheet = (
  campaign: CampaignType,
  accountId: string,
  dropId: string,
): void => {
  closePlatformSheets();
  app.campaignSheet = { key: campaign.id, accountId, dropId };
};

export const closeSheets = (): void => {
  app.campaignSheet = null;
  closePlatformSheets();
};
