import type { CampaignType } from "../bindings/CampaignType";
import type { MinerEventType } from "../bindings/MinerEventType";
import { campaignOwnImage } from "../../platform/campaigns";
import { account } from "../state/app.svelte";
import { PictureKind } from "../../components/ui/picture.constants";
import { BoxArtSize } from "../format.constants";
import { boxArt } from "../format.utils";
import type { TextCategoryType } from "../text.utils";
import { campaignOf, catalogueCampaign } from "./catalogue.svelte";
import { textCategory } from "./categories.utils";

// ! What stands for a campaign named in a sentence: its own picture, else its first reward's (which
// is the campaign's too), `undefined` when it has neither (the caller shows its game's box art).
export const campaignPicture = (campaign: CampaignType): string | undefined =>
  campaignOwnImage(campaign) ??
  campaign.drops.flatMap((drop) => drop.benefits).find((benefit) => benefit.image_url)?.image_url;

export const eventCampaignPicture = (event: MinerEventType): string | undefined => {
  const id = event.context.campaign_id;

  if (id === undefined) {
    return undefined;
  }

  const owner = account(event.account_id);
  const campaign = owner ? campaignOf(owner, id) : catalogueCampaign(id);

  return campaign && campaignPicture(campaign);
};

export type EventPictureType = { src: string; kind: PictureKind };

// ! An event about a campaign shows the campaign's picture, its game's box art without one.
export const eventCampaignArt = (event: MinerEventType): EventPictureType | null => {
  const own = eventCampaignPicture(event);

  if (own) {
    return { src: own, kind: PictureKind.TILE };
  }

  const art = event.context.campaign_id
    ? boxArt(event.context.art, BoxArtSize.ACTIVITY)
    : undefined;

  return art ? { src: art, kind: PictureKind.GAME } : null;
};

// ! The game of an event, a campaign's or the one its channel played, shown beside its sentence
// rather than inside it.
export const eventGame = (event: MinerEventType): TextCategoryType | null =>
  event.context.category
    ? textCategory({
        name: event.context.category,
        box_art_url: event.context.art,
        slug: event.context.category_slug,
      })
    : null;
