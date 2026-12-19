// ! What a badge says, the only thing a caller chooses: one meaning has one look (`BADGE_MEANING_VARIANTS`),
// never a colour picked per screen. The same table as twitch-alerts.com's and kick-alerts.com's badges.
export enum BadgeMeaning {
  // ! On, running, connected, enabled: an account farming, a channel watched.
  ACTIVE = "ACTIVE",
  // ! Done successfully: claimed, earned, owned.
  DONE = "DONE",
  // ! Something to look at or to fix: not linked, no live channel, a warning.
  ATTENTION = "ATTENTION",
  // ! Paused: by hand, until a time, or a daily quiet window.
  PAUSED = "PAUSED",
  // ! Failed, refused, blocked: an error, a sign-in needed, a session expired.
  ERROR = "ERROR",
  BANNED = "BANNED",
  // ! The time left before something ends, under a day.
  ENDING_SOON = "ENDING_SOON",
  LIVE = "LIVE",
  // ! Under way or not started yet: in progress, starting, waiting its turn, not started.
  PENDING = "PENDING",
  CHANGED = "CHANGED",
  ADMIN = "ADMIN",
  // ! A paid offer: a subscription to the channel.
  PREMIUM = "PREMIUM",
  // ! A feature still in beta.
  BETA = "BETA",
  // ! New since the last visit, or new to do: a reward ready to claim.
  NEW = "NEW",
  // ! The one chosen: the current version, the chosen target.
  SELECTED = "SELECTED",
  CURRENT = "CURRENT",
  // ! An account or a campaign farms or gives Drops.
  DROPS = "DROPS",
  // ! An account or a campaign farms or gives Badges.
  BADGES = "BADGES",
  // ! An account or a campaign farms or gives channel points.
  POINTS = "POINTS",
  // ! A fact about a thing: a version, a reason, a requirement.
  LABEL = "LABEL",
  // ! Over: an ended campaign, an expired or removed item.
  ENDED = "ENDED",
  // ! Off: disabled, inactive, stopped, not available, ignored.
  OFF = "OFF",
  // ! A number: a count, a usage, days.
  COUNT = "COUNT",
  // ! The time left before something ends, a day or more.
  TIME_LEFT = "TIME_LEFT",
}

// ! How a meaning is drawn: chosen through `BADGE_MEANING_VARIANTS` only, never by a caller.
export enum BadgeVariant {
  SUCCESS = "SUCCESS",
  WARNING = "WARNING",
  PAUSED = "PAUSED",
  DANGER = "DANGER",
  LIVE = "LIVE",
  INFO = "INFO",
  BRAND = "BRAND",
  BETA = "BETA",
  NEW = "NEW",
  HIGHLIGHT = "HIGHLIGHT",
  OUTLINE = "OUTLINE",
  SECONDARY = "SECONDARY",
  DROPS = "DROPS",
  BADGES = "BADGES",
  POINTS = "POINTS",
}

export const BADGE_MEANING_VARIANTS: Readonly<Record<BadgeMeaning, BadgeVariant>> = {
  [BadgeMeaning.ACTIVE]: BadgeVariant.SUCCESS,
  [BadgeMeaning.DONE]: BadgeVariant.SUCCESS,
  [BadgeMeaning.ATTENTION]: BadgeVariant.WARNING,
  [BadgeMeaning.PAUSED]: BadgeVariant.PAUSED,
  [BadgeMeaning.ERROR]: BadgeVariant.DANGER,
  [BadgeMeaning.BANNED]: BadgeVariant.DANGER,
  [BadgeMeaning.ENDING_SOON]: BadgeVariant.DANGER,
  [BadgeMeaning.LIVE]: BadgeVariant.LIVE,
  [BadgeMeaning.PENDING]: BadgeVariant.INFO,
  [BadgeMeaning.CHANGED]: BadgeVariant.INFO,
  [BadgeMeaning.ADMIN]: BadgeVariant.INFO,
  [BadgeMeaning.PREMIUM]: BadgeVariant.BRAND,
  [BadgeMeaning.BETA]: BadgeVariant.BETA,
  [BadgeMeaning.NEW]: BadgeVariant.NEW,
  [BadgeMeaning.SELECTED]: BadgeVariant.HIGHLIGHT,
  [BadgeMeaning.CURRENT]: BadgeVariant.HIGHLIGHT,
  [BadgeMeaning.DROPS]: BadgeVariant.DROPS,
  [BadgeMeaning.BADGES]: BadgeVariant.BADGES,
  [BadgeMeaning.POINTS]: BadgeVariant.POINTS,
  [BadgeMeaning.LABEL]: BadgeVariant.OUTLINE,
  [BadgeMeaning.ENDED]: BadgeVariant.OUTLINE,
  [BadgeMeaning.OFF]: BadgeVariant.SECONDARY,
  [BadgeMeaning.COUNT]: BadgeVariant.SECONDARY,
  [BadgeMeaning.TIME_LEFT]: BadgeVariant.SECONDARY,
};
