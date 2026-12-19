import type { IconName } from "../../lib/icons.constants";

// ! INLINE is 1.15 em of the text; COVER fills its parent's width at the kind's ratio.
export enum ThumbSize {
  INLINE = "INLINE",
  COVER = "COVER",
  XS = "XS",
  SM = "SM",
  MD = "MD",
  LG = "LG",
  XL = "XL",
  LIST = "LIST",
}

// ! What a picture shows decides its shape (`PICTURE_SHAPES`); no caller writes one.
// GAME is box art in a list or a sentence (up to 40 px tall), BOX_ART the same art shown large;
// GAME_ICON a game's square store icon; TILE a badge, an emote or a reward, whole on its tile.
export enum PictureKind {
  CHANNEL = "CHANNEL",
  PERSON = "PERSON",
  GAME = "GAME",
  BOX_ART = "BOX_ART",
  GAME_ICON = "GAME_ICON",
  TILE = "TILE",
}

export const PICTURE_SHAPES: Record<PictureKind, { ratio: number; corners: string; fit: string }> =
  {
    [PictureKind.CHANNEL]: { ratio: 1, corners: "rounded-lg", fit: "object-cover" },
    [PictureKind.PERSON]: { ratio: 1, corners: "rounded-full", fit: "object-cover" },
    [PictureKind.GAME]: { ratio: 3 / 4, corners: "rounded-[2px]", fit: "object-cover" },
    [PictureKind.BOX_ART]: { ratio: 3 / 4, corners: "rounded-lg", fit: "object-cover" },
    [PictureKind.GAME_ICON]: { ratio: 1, corners: "rounded-lg", fit: "object-cover" },
    [PictureKind.TILE]: { ratio: 1, corners: "rounded-lg", fit: "object-contain p-0.75" },
  };

// ! Every picture inside a line of text: 1.15 times the text tall, whatever its kind.
export const INLINE_PICTURE_HEIGHT_CLASSES = "h-[1.15em]";

// ! The miners' pixel mark (`app-mark.svg`) is 16 grid pixels wide: under one screen pixel per grid
// pixel, its top and bottom rows vanish and it looks cropped. Inline, it takes the 16 px multiple
// nearest 1.15 em, never less than 16 px.
export const INLINE_PIXEL_MARK_SIZE_CLASSES = "size-[max(16px,round(nearest,1.15em,16px))]";

// ! Why a raw `<img>` draws no kind's shape (`data-picture-exempt`); every other picture goes
// through `Thumb` or `AvatarImage`, which mark it with its kind (`data-picture`).
export enum PictureExemption {
  LOGO = "logo",
  QR_CODE = "qr-code",
  MESSAGE_PREVIEW = "message-preview",
  IN_TILE = "in-tile",
  BARE = "bare",
}

export const THUMB_PIXELS: Record<
  Exclude<ThumbSize, ThumbSize.INLINE | ThumbSize.COVER>,
  number
> = {
  [ThumbSize.XS]: 20,
  [ThumbSize.SM]: 28,
  [ThumbSize.MD]: 36,
  [ThumbSize.LG]: 48,
  [ThumbSize.XL]: 64,
  [ThumbSize.LIST]: 40,
};

export type TiledArtKind = PictureKind.GAME | PictureKind.CHANNEL;

export const ART_TILES: Record<
  TiledArtKind,
  { width: number; height: number; stepX: number; stepY: number }
> = {
  [PictureKind.GAME]: { width: 27, height: 36, stepX: 30, stepY: 39 },
  [PictureKind.CHANNEL]: { width: 30, height: 30, stepX: 33, stepY: 33 },
};

export enum AvatarSize {
  INLINE = "INLINE",
  XS = "XS",
  SM = "SM",
  MD = "MD",
  LG = "LG",
}

export const AVATAR_CLASSES: Record<AvatarSize, string> = {
  // ! Its initial is drawn at 0.6 of the text, which also scales its own em: the box is 1.15 em of the text.
  [AvatarSize.INLINE]: "h-[calc(1.15em/0.6)] aspect-square text-[0.6em]",
  [AvatarSize.XS]: "size-5 text-initial-xs",
  [AvatarSize.SM]: "size-6.5 text-initial-sm",
  [AvatarSize.MD]: "size-8 text-xs",
  [AvatarSize.LG]: "size-11 text-base",
};

export type StackedAvatarSize = AvatarSize.XS | AvatarSize.SM;

// ! Each picture of a stack covers about a third of the one before it.
export const AVATAR_STACK_OVERLAP_CLASSES: Record<StackedAvatarSize, string> = {
  [AvatarSize.XS]: "-space-x-1.5",
  [AvatarSize.SM]: "-space-x-2",
};

// ! A picture missing or failed: its name's initials on the name's own colour (`avatarBackground`).
export const PICTURE_INITIALS_CLASSES =
  "text-white ring-1 ring-black/10 ring-inset dark:ring-white/20";

// ! What a picture shows without its image: the initials of what it names, or, for an event's
// picture, the event's icon.
export type PictureFallbackType = { name: string } | { icon: IconName };

// ! Never translated, as on the platform, so it fits the picture; screen readers hear the translated "live".
export const LIVE_TAG = "LIVE";

export const LIVE_TAG_CLASSES: Partial<Record<AvatarSize, string>> = {
  [AvatarSize.SM]: "px-0.5 text-live-tag-sm/3",
  [AvatarSize.MD]: "px-1 text-live-tag-sm/3",
  [AvatarSize.LG]: "px-1 text-live-tag/3.5",
};
