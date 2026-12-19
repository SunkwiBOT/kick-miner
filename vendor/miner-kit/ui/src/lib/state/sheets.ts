import type { CampaignType } from "../bindings/CampaignType";
import { closePlatformSheets } from "../../platform/sheets";
import { app } from "./app.svelte";

// ! One sheet at a time: opening one closes the other, never a second sheet on top.
export const openCampaignSheet = (campaign: CampaignType, accountId: string | null): void => {
  closePlatformSheets();
  app.campaignSheet = { key: campaign.id, accountId };
};

export const closeSheets = (): void => {
  app.campaignSheet = null;
  closePlatformSheets();
};
