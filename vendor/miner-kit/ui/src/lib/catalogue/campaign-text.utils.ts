import type { CampaignType } from "../bindings/CampaignType";
import { t } from "../i18n/i18n.svelte";
import { strong } from "../text.utils";

// ! Same facet the catalogue card and the campaign dialog both show: allowed channels first,
// the categories a sitewide quest lists next, any channel in the category last.
export const campaignChannelsText = (campaign: CampaignType): string =>
  campaign.allowed_channels.length
    ? t.campaign_channels_some({ channelCount: strong(campaign.allowed_channels.length) })
    : campaign.categories.length > 1
      ? t.campaign_channels_categories({ categoryCount: strong(campaign.categories.length) })
      : t.campaign_channels_any();
