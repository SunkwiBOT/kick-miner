import type { Component } from "svelte";

import type { CountedType, FreeReason } from "../accounts/places.utils";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { number, points } from "../format.utils";
import { t } from "../i18n/i18n.svelte";
import { strong } from "../text.utils";

// ! How much more a subscribed channel gives per minute, from the lowest tier to the highest:
// the same value twice for a platform with one rate.
export type SubPointsMultipliersType = { min: number; max: number };

export const subscriberPriorityHint = ({ min, max }: SubPointsMultipliersType): string =>
  min === max
    ? t.channel_points_subscriber_priority_hint({ multiplier: strong(number(min)) })
    : t.channel_points_subscriber_priority_hint_multipliers({
        minMultiplier: strong(number(min)),
        maxMultiplier: strong(number(max)),
      });

// ! A channel whose bets stopped at its loss limit: what they lost, the limit, and where a new
// count starts from.
export const bettingStoppedText = (
  login: string | undefined,
  lost: number,
  limit: number,
): string =>
  t.betting_stopped_notice({
    lost: points(lost, login),
    limit: points(limit, login),
    start: points(0, login),
  });

// ! A platform's own way to support the project from an idle slot's tip, when the account does not
// yet: the free places' sentence with the offer in it, its button (the channel's own login, for its
// picture), what it turns on, and what tells more about it.
export type SupportOfferType = {
  free: (reason: FreeReason, count: CountedType) => string;
  label: () => string;
  // ! The offer as a card of an empty channels page: its name and what it does.
  title: () => string;
  hint: () => string;
  login: string;
  enable: () => Promise<boolean>;
  more: () => void;
};

export type SupportOfferOfType = (account: AccountSnapshotType) => SupportOfferType | null;

// ! A notice the app shows above an account's channel points page; `besideChannels` while the
// channels list is the tab shown.
export type PointsBannerPropsType = {
  account: AccountSnapshotType;
  besideChannels: boolean;
  onchannels: () => void;
  // ! Drawn again beside the page's tabs: its « ? » once closed.
  help?: boolean;
};

// ! The texts of the app's support channel's own row in the channels list.
export type SupportSlotType = { hint: (follows: boolean) => string; keep: () => string };

// ! The one « Support » badge (`SupportBadge`): its label, and its popover's title and body.
export type SupportBadgeType = { label: () => string; title: () => string; details: Component };
