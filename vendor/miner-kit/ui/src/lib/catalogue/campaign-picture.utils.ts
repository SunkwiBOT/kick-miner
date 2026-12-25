import type { CampaignType } from "../bindings/CampaignType";
import type { MinerEventType } from "../bindings/MinerEventType";
import type { TimedDropType } from "../bindings/TimedDropType";
import { campaignOwnImage } from "../../platform/campaigns";
import { PictureKind, ThumbSize } from "../../components/ui/picture.constants";
import type { TextCategoryType, TextPictureType } from "../text.utils";
import { textCategory } from "./categories.utils";

// ! What stands for a campaign named in a sentence: its own picture, else its first reward's (which
// is the campaign's too), `undefined` when it has neither (the caller shows its game's box art).
export const campaignPicture = (campaign: CampaignType): string | undefined =>
  campaignOwnImage(campaign) ??
  campaign.drops.flatMap((drop) => drop.benefits).find((benefit) => benefit.image_url)?.image_url;

export const tilePicture = (
  url: string | undefined,
  color?: string,
): TextPictureType | undefined => (url ? { url, kind: PictureKind.TILE, color } : undefined);

export const rewardPicture = (drop: TimedDropType): TextPictureType | undefined =>
  tilePicture(drop.benefits.at(0)?.image_url);

// ! The tile as wide as a game's box art of each size, so a list's rows stay aligned.
const TILE_SIZES: Partial<Record<ThumbSize, ThumbSize>> = {
  [ThumbSize.XL]: ThumbSize.LG,
  [ThumbSize.LG]: ThumbSize.MD,
};

// ! A campaign of no category shows its own reward's picture, whole on its tile; any other the box
// art of its game.
export const campaignArtShape = (
  campaign: CampaignType | undefined,
  size: ThumbSize,
): { kind: PictureKind; size: ThumbSize } =>
  campaign && !campaign.category.name
    ? { kind: PictureKind.TILE, size: TILE_SIZES[size] ?? size }
    : { kind: PictureKind.BOX_ART, size };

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
