export enum LinkSize {
  SM = "SM",
  MD = "MD",
  LG = "LG",
}

// ! The underline sits below the line box (offset 3px, 0.16em on hover): only the width is clipped, never the height.
// `clip` makes no scroll container, so a flex item keeps its text's width as its minimum: `min-w-0` lets it shrink.
const TRUNCATE_WITH_UNDERLINE = "min-w-0 overflow-x-clip text-ellipsis whitespace-nowrap";

export const LINK_SIZES: Record<
  LinkSize,
  { text: string; icon: number; fit: string; cuts: boolean }
> = {
  [LinkSize.SM]: { text: "text-xs", icon: 12, fit: TRUNCATE_WITH_UNDERLINE, cuts: true },
  [LinkSize.MD]: { text: "", icon: 13, fit: TRUNCATE_WITH_UNDERLINE, cuts: true },
  [LinkSize.LG]: { text: "text-lg", icon: 16, fit: "break-all", cuts: false },
};

// ! MUTED is the quiet link of a meta line (the version under the sidebar): it keeps its row's muted tone.
// BRAND is the app's name at the top of the sidebar, as heavy as a title.
export enum LinkTone {
  STRONG = "STRONG",
  MUTED = "MUTED",
  BRAND = "BRAND",
}

export const LINK_TONES: Record<LinkTone, string> = {
  [LinkTone.STRONG]: "font-semibold text-foreground",
  [LinkTone.MUTED]: "font-medium text-muted-foreground",
  [LinkTone.BRAND]: "font-bold text-foreground",
};

// ! A link is underlined at rest; PLAIN is the one exception, for the app's own marks (its name and version in
// the sidebar): no underline at rest, the same reaction as any link on hover.
export enum LinkRest {
  UNDERLINED = "UNDERLINED",
  PLAIN = "PLAIN",
}

export const LINK_RESTS: Record<LinkRest, string> = {
  [LinkRest.UNDERLINED]: "",
  [LinkRest.PLAIN]: "decoration-transparent link-active:decoration-link",
};

// ! The picture before a link's name, one link with it: a little larger while the link is pointed at or
// focused, moving nothing around it (transform only).
export const LINK_PICTURE_CLASSES = "transition-transform duration-120 link-active:scale-108";

// ! A row of links' own link: the one tabbed to and read, not its picture's twin (`LinkTwin`). Its hit
// area covers the whole `data-row-link` row (links.css).
export const ROW_LINK_SELECTOR =
  'a[href]:not([tabindex="-1"]), button:not(:disabled):not([tabindex="-1"])';

// ! Where an external link shows its icon, before (START) or after (END) the name: it takes no room,
// fading in on hover or focus only over what sits beside the name, so the text around never moves.
export enum LinkMark {
  NONE = "NONE",
  START = "START",
  END = "END",
}

// ! WRAP: a list of names that wraps. COLUMN: one name per row.
export enum NameListKind {
  WRAP = "WRAP",
  COLUMN = "COLUMN",
}
