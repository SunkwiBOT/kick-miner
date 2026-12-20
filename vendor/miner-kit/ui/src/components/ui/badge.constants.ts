import {
  BADGE_MEANING_VARIANTS,
  type BadgeMeaning,
  BadgeVariant,
} from "../../lib/badge-meanings.constants";

// ! The sites' rules: a tinted state wears a faint border in its accent, an outline only its border, a grey only
// its fill. Each colour has its surface, text and accent tokens in both themes (`theme.css`). The fill is
// `--badge-tint`, so a badge over a picture can lay it on an opaque ground (`media.css`).
const BADGE_VARIANT_CLASSES: Readonly<Record<BadgeVariant, string>> = {
  [BadgeVariant.SUCCESS]:
    "border-success-emphasis/30 [--badge-tint:var(--success)] text-success-foreground",
  [BadgeVariant.WARNING]:
    "border-warning-emphasis/30 [--badge-tint:var(--warning)] text-warning-foreground",
  [BadgeVariant.PAUSED]:
    "border-paused-emphasis/30 [--badge-tint:var(--paused)] text-paused-foreground",
  [BadgeVariant.DANGER]:
    "border-destructive/30 [--badge-tint:color-mix(in_oklab,var(--destructive)_15%,transparent)] text-destructive-foreground",
  [BadgeVariant.LIVE]: "border-transparent [--badge-tint:var(--live)] text-live-foreground",
  [BadgeVariant.INFO]: "border-info-emphasis/30 [--badge-tint:var(--info)] text-info-foreground",
  [BadgeVariant.BRAND]:
    "border-link/35 [--badge-tint:color-mix(in_oklab,var(--primary)_12%,var(--card))] text-link",
  [BadgeVariant.BETA]: "border-beta-emphasis/30 [--badge-tint:var(--beta)] text-beta-foreground",
  [BadgeVariant.NEW]: "border-new-emphasis/30 [--badge-tint:var(--new)] text-new-foreground",
  [BadgeVariant.HIGHLIGHT]: "border-link/70 [--badge-tint:transparent] text-link",
  [BadgeVariant.OUTLINE]: "border-border-strong [--badge-tint:transparent] text-muted-foreground",
  [BadgeVariant.SECONDARY]:
    "border-transparent [--badge-tint:color-mix(in_oklab,var(--foreground)_10%,transparent)] text-foreground",
  [BadgeVariant.DROPS]:
    "border-drops-emphasis/30 [--badge-tint:var(--drops)] text-drops-foreground",
  [BadgeVariant.BADGES]:
    "border-badges-emphasis/30 [--badge-tint:var(--badges)] text-badges-foreground",
  [BadgeVariant.POINTS]:
    "border-points-emphasis/30 [--badge-tint:var(--points)] text-points-foreground",
};

// ! The miners' own looks, outside the meanings shared with the sites (`BADGE_MEANING_VARIANTS`):
// the « Support » badge's gold (`SupportBadge`), a reward's type in its platform's colour, white
// text on the dark theme and black on the light one (each app's `--reward-kind` tokens).
export enum BadgeLook {
  SUPPORT = "SUPPORT",
  REWARD_KIND = "REWARD_KIND",
}

const BADGE_LOOK_CLASSES: Readonly<Record<BadgeLook, string>> = {
  [BadgeLook.SUPPORT]:
    "border-support-foreground/80 [--badge-tint:var(--support)] text-support-foreground",
  [BadgeLook.REWARD_KIND]:
    "border-transparent [--badge-tint:var(--reward-kind)] text-reward-kind-foreground",
};

export const badgeClasses = (meaning: BadgeMeaning | BadgeLook): string =>
  `bg-(--badge-tint) ${
    meaning in BADGE_LOOK_CLASSES
      ? BADGE_LOOK_CLASSES[meaning as BadgeLook]
      : BADGE_VARIANT_CLASSES[BADGE_MEANING_VARIANTS[meaning as BadgeMeaning]]
  }`;

// ! The shadcn base under a badge (`Badge`) and under a chip (a streamer, a tag, « +N »): a chip is a control,
// not a state, and keeps its own outlined grey, its link hover included.
export enum BadgeKind {
  BADGE = "BADGE",
  CHIP = "CHIP",
}

export const BADGE_KIND_VARIANTS: Readonly<Record<BadgeKind, "outline" | "secondary">> = {
  [BadgeKind.BADGE]: "outline",
  [BadgeKind.CHIP]: "secondary",
};

export const BADGE_CHIP_CLASSES =
  "border-muted-foreground/80 bg-(--badge-tint) [--badge-tint:color-mix(in_oklab,var(--foreground)_10%,transparent)] text-foreground [a]:hover:bg-foreground/15";

// ! A badge's shape: its label, or a count laid on an icon's or an avatar's corner (round: a circle for one
// digit, a pill for more), as the sites' `BadgeSize.BUBBLE`.
export enum BadgeSize {
  LABEL = "LABEL",
  BUBBLE = "BUBBLE",
}

export const BADGE_SIZE_CLASSES: Readonly<Record<BadgeSize, string>> = {
  [BadgeSize.LABEL]: "",
  [BadgeSize.BUBBLE]:
    "h-3.5 min-w-3.5 rounded-full px-0.5 py-0 text-[9px] leading-none tabular-nums",
};

// ! A count on a filled or chosen surface (the chosen segment's accent): outlined in that surface's own
// text colour, the same on the sites' chosen tab.
export const COUNT_ON_FILL_CLASSES = "border-current bg-transparent text-current";

export const BADGE_MARQUEE_PX_PER_SECOND = 30;

// ! The share of each lap spent moving: `badge-marquee` in `theme.css` rests from 0 to 20 % and from 80 to 100 %.
export const BADGE_MARQUEE_TRAVEL_SHARE = 0.6;

const DOT_VARIANT_CLASSES: Readonly<Record<BadgeVariant, string>> = {
  [BadgeVariant.SUCCESS]: "bg-success-emphasis ring-3 ring-success",
  [BadgeVariant.WARNING]: "bg-warning-emphasis",
  [BadgeVariant.PAUSED]: "bg-paused-emphasis",
  [BadgeVariant.DANGER]: "bg-destructive",
  [BadgeVariant.LIVE]: "bg-live",
  [BadgeVariant.INFO]: "bg-info-emphasis",
  [BadgeVariant.BRAND]: "bg-primary",
  [BadgeVariant.BETA]: "bg-beta-emphasis",
  [BadgeVariant.NEW]: "bg-new-emphasis",
  [BadgeVariant.HIGHLIGHT]: "bg-link",
  [BadgeVariant.OUTLINE]: "bg-muted-foreground",
  [BadgeVariant.SECONDARY]: "bg-muted-foreground",
  [BadgeVariant.DROPS]: "bg-drops-emphasis",
  [BadgeVariant.BADGES]: "bg-badges-emphasis",
  [BadgeVariant.POINTS]: "bg-points-emphasis",
};

export const dotClasses = (meaning: BadgeMeaning): string =>
  DOT_VARIANT_CLASSES[BADGE_MEANING_VARIANTS[meaning]];

// ! A decorative icon beside a neutral label (a filter tab, a sentence's icon) tinted in its
// meaning's accent, the text itself staying the normal foreground: `StateMessage`'s pattern.
const ICON_VARIANT_CLASSES: Readonly<Record<BadgeVariant, string>> = {
  [BadgeVariant.SUCCESS]: "text-success-emphasis",
  [BadgeVariant.WARNING]: "text-warning-emphasis",
  [BadgeVariant.PAUSED]: "text-paused-emphasis",
  [BadgeVariant.DANGER]: "text-destructive",
  [BadgeVariant.LIVE]: "text-live-emphasis",
  [BadgeVariant.INFO]: "text-info-emphasis",
  [BadgeVariant.BRAND]: "text-primary",
  [BadgeVariant.BETA]: "text-beta-emphasis",
  [BadgeVariant.NEW]: "text-new-emphasis",
  [BadgeVariant.HIGHLIGHT]: "text-link",
  [BadgeVariant.OUTLINE]: "",
  [BadgeVariant.SECONDARY]: "",
  [BadgeVariant.DROPS]: "text-drops-emphasis",
  [BadgeVariant.BADGES]: "text-badges-emphasis",
  [BadgeVariant.POINTS]: "text-points-emphasis",
};

export const iconClasses = (meaning: BadgeMeaning): string =>
  ICON_VARIANT_CLASSES[BADGE_MEANING_VARIANTS[meaning]];
