import type { Component } from "svelte";

import type {
  PointsBannerPropsType,
  SupportBadgeType,
  SupportOfferOfType,
  SupportSlotType,
} from "../lib/points/points.utils";

// ! Kick has no support channel to offer.
export const supportOffer: SupportOfferOfType | null = null;

export const supportChannel = (): string | null => null;

export const PLATFORM_SUPPORT_SLOT: SupportSlotType | null = null;

export const PLATFORM_SUPPORT_BADGE: SupportBadgeType | null = null;

export const PLATFORM_POINTS_BANNERS: Component<PointsBannerPropsType>[] = [];
