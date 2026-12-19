import { BadgeMeaning } from "../../lib/badge-meanings.constants";
import type { CampaignType } from "../../lib/bindings/CampaignType";
import { PLATFORM_PLACES } from "../../platform/page-views";
import { ProgressFill } from "./ui.constants";

// ! A reward type's bar is drawn in the colour of that type's badge (Drops, Badges, channel
// points); any other meaning keeps the primary colour.
const MEANING_FILLS: Partial<Record<BadgeMeaning, ProgressFill>> = {
  [BadgeMeaning.DROPS]: ProgressFill.DROPS,
  [BadgeMeaning.BADGES]: ProgressFill.BADGES,
  [BadgeMeaning.POINTS]: ProgressFill.POINTS,
};

export const meaningFill = (meaning: BadgeMeaning): ProgressFill =>
  MEANING_FILLS[meaning] ?? ProgressFill.PRIMARY;

// ! A campaign's bars: the Badges colour for one that gives a badge, the Drops one otherwise.
export const campaignFill = (campaign: CampaignType | null | undefined): ProgressFill =>
  campaign && PLATFORM_PLACES.badge(campaign) ? ProgressFill.BADGES : ProgressFill.DROPS;
