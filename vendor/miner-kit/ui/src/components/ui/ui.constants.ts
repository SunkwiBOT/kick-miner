import { IconName } from "../../lib/icons.constants";
import { INLINE_PICTURE_HEIGHT_CLASSES } from "./picture.constants";

export enum BalanceAlign {
  START = "START",
  END = "END",
  // ! Under the name in a narrow container, on the right edge from `@sm`.
  WRAP = "WRAP",
}

export const COPIED_FEEDBACK_MS = 1_800;

export const EMPTY_VALUE = "-";

export enum CopyLayout {
  ICON = "ICON",
  LABELLED = "LABELLED",
}

export enum MetaLayout {
  ROW = "ROW",
  STACKED = "STACKED",
}

export enum NoticeTone {
  INFO = "INFO",
  // ! Advice the user may act on, in the warning's orange with a light bulb.
  TIP = "TIP",
  WARNING = "WARNING",
  DANGER = "DANGER",
}

export const NOTICE_TONE_CLASSES: Record<NoticeTone, string> = {
  [NoticeTone.INFO]: "border-info-emphasis/40 bg-info text-info-foreground",
  [NoticeTone.TIP]: "border-warning-emphasis/40 bg-warning text-warning-foreground",
  [NoticeTone.WARNING]: "border-warning-emphasis/40 bg-warning text-warning-foreground",
  [NoticeTone.DANGER]: "border-destructive/40 bg-destructive/10 text-destructive-foreground",
};

// ! Only a danger interrupts a screen reader; a warning waits its turn; a tip or an aside is read in place.
export const NOTICE_TONE_ROLES: Record<NoticeTone, "alert" | "status" | "note"> = {
  [NoticeTone.INFO]: "note",
  [NoticeTone.TIP]: "note",
  [NoticeTone.WARNING]: "status",
  [NoticeTone.DANGER]: "alert",
};

export const NOTICE_TONE_ICONS: Record<NoticeTone, IconName> = {
  [NoticeTone.INFO]: IconName.BELL,
  [NoticeTone.TIP]: IconName.LIGHTBULB,
  [NoticeTone.WARNING]: IconName.ALERT,
  [NoticeTone.DANGER]: IconName.ALERT,
};

// ! Where a progress bar's count sits: right after the bar, centred under it, or under it from its start.
export enum ProgressLayout {
  BESIDE = "BESIDE",
  CENTRED = "CENTRED",
  UNDER = "UNDER",
}

export const PROGRESS_COUNT_CLASSES: Record<ProgressLayout, string> = {
  [ProgressLayout.BESIDE]: "min-w-18 justify-items-start text-xs",
  [ProgressLayout.CENTRED]: "justify-items-center text-tiny",
  [ProgressLayout.UNDER]: "justify-items-start text-xs",
};

// ! What a bar's filled part is painted with: the primary colour, the premium gradient (the app's
// `--progress-premium-from` to `--progress-premium-to`) for a count that leads to premium days, or
// the reward type's own colour (Drops, badges, channel points), the same in every place.
export enum ProgressFill {
  PRIMARY = "PRIMARY",
  PREMIUM = "PREMIUM",
  DROPS = "DROPS",
  BADGES = "BADGES",
  POINTS = "POINTS",
}

// ! A Drop's bar moves only while a slot farms it; a Drop nobody farms now is grey and still. Any
// other count (a badge, a level, a download) stays still.
export enum ProgressLook {
  MINED = "MINED",
  IDLE = "IDLE",
  PLAIN = "PLAIN",
}

export const dropLook = (mined: boolean): ProgressLook =>
  mined ? ProgressLook.MINED : ProgressLook.IDLE;

export enum PanelWidth {
  MD = "420px",
  LG = "460px",
  XL = "560px",
}

export const CARD_LIFT_CLASSES =
  "transition-[translate,box-shadow] duration-150 group-hover:translate-x-0.75 group-hover:-translate-y-0.75 group-hover:shadow-[-4px_4px_0_var(--primary)] group-focus-visible:translate-x-0.75 group-focus-visible:-translate-y-0.75 group-focus-visible:shadow-[-4px_4px_0_var(--primary)] group-has-focus-visible:translate-x-0.75 group-has-focus-visible:-translate-y-0.75 group-has-focus-visible:shadow-[-4px_4px_0_var(--primary)]";

// ! The button's `::after` covers its nearest positioned row or card, so all of it opens; the other
// controls there sit outside the button, raised with `RAISED_CLASSES`.
export const STRETCHED_BUTTON_CLASSES =
  "text-left outline-hidden after:absolute after:inset-0 focus-visible:after:outline-2 focus-visible:after:-outline-offset-2 focus-visible:after:outline-ring focus-visible:after:outline-solid";

// ! Clicks between the raised children still reach the stretched button under them.
export const RAISED_CLASSES = "pointer-events-none relative z-10 *:pointer-events-auto";

// ! Between a picture and the name beside it, loaded or not: a quarter of the text, room enough
// for the picture's hover growth (`LINK_PICTURE_CLASSES`) without meeting the name.
export const INLINE_PICTURE_GAP_CLASSES = "gap-[0.25em]";
// ! The same room, on a picture laid inline before its name rather than in a flex box.
export const INLINE_PICTURE_END_GAP_CLASSES = "me-[0.25em]";

// ! A picture beside a name in running text: its bottom on the baseline, then lowered so its centre meets the x-height's, leaving the line's baseline alone.
export const INLINE_PICTURE_CLASSES =
  "inline-flex shrink-0 self-baseline translate-y-[calc(50%-0.3em)]";

// ! A value in a sentence: its weight follows the text around it, its colour is its sentence's, the
// main text's in a grey one (`--value-weight`, `--value-color`, values.css).
export const VALUE_CLASSES = "font-(--value-weight) [color:var(--value-color,currentColor)]";

// ! The platform's points icon: the link colour, its text's where that text has a tone of its own
// (`--points-icon-color`, values.css).
export const POINTS_ICON_CLASSES = `${INLINE_PICTURE_HEIGHT_CLASSES} aspect-square w-auto [color:var(--points-icon-color,var(--color-link))]`;

export const TILE_CLASSES = "flex min-w-0 items-center gap-2.5 rounded-lg border p-2";

// ! The whole tile is the link: hovering anywhere on it lights its title like any in-app link.
export const TILE_INTERACTIVE_CLASSES =
  "group/link text-left transition-colors hover:bg-accent focus-visible:bg-accent";

// ! A list that scrolls inside a window takes a part of the screen only: on a short one, what follows
// it in the window still shows, so nobody misses it. `--window-list-height`: a list's own height.
export const WINDOW_LIST_CLASSES = "max-h-[min(var(--window-list-height,20rem),30dvh)]";

// ! A list row's hover and selected tints: one surface filling the whole row, edge to edge, with the
// corners of the box it sits in, whatever its content's indent, so a nested row highlights like its
// group. Drawn behind the row's content, which stays whole on it.
export const ROW_SURFACE_CLASSES =
  "relative isolate rounded-[inherit] before:pointer-events-none before:absolute before:inset-0 before:-z-10 before:rounded-[inherit] before:transition-colors";

export const ROW_HOVER_CLASSES = "hover:before:bg-accent";

// ! The hover of a row of links: only a row holding its link lights up.
export const ROW_LINK_HOVER_CLASSES = "[&:has(a[href])]:hover:before:bg-accent";

// ! A toggle button that is on (a pinned campaign's pin): coloured on a tint, never struck through.
export const PRESSED_CLASSES = "bg-primary/15 text-link hover:bg-primary/25 hover:text-link";

// ! How far a scroll box's content fades out at an edge where more of it hides.
export const EDGE_FADE_PX = 24;

// ! The selected segment wears the app's accent fill: the choice reads at a glance in every
// segmented control.
export const SEGMENT_CLASSES =
  "h-[25px] px-2.5 disabled:cursor-help disabled:opacity-50 aria-disabled:cursor-help aria-disabled:opacity-50 not-data-active:not-disabled:not-aria-disabled:hover:text-foreground/60 data-active:border-transparent data-active:bg-primary data-active:text-primary-foreground data-active:shadow-sm dark:data-active:border-transparent dark:data-active:bg-primary dark:data-active:text-primary-foreground data-active:not-disabled:not-aria-disabled:hover:text-primary-foreground dark:data-active:not-disabled:not-aria-disabled:hover:text-primary-foreground";
