import { BadgeMeaning } from "../badge-meanings.constants";
import { PointsReason } from "../bindings/PointsReason";
import { t } from "../i18n/i18n.svelte";
import { IconName } from "../icons.constants";
import {
  PLATFORM_POINTS_REASONS,
  type PlatformBadgedReasonType,
} from "../../platform/points-reasons";

export type PointsReasonViewType = {
  label: () => string;
  hint: () => string;
  icon: IconName;
  meaning: BadgeMeaning;
};

// ! Why a channel is watched for its points, on every platform; the platform's own reasons come
// from `platform/points-reasons`.
const SHARED_POINTS_REASONS = {
  [PointsReason.SUBSCRIBED]: {
    label: () => t.channel_points_reason_subscribed(),
    hint: () => t.channel_points_reason_subscribed_hint(),
    icon: IconName.STAR,
    meaning: BadgeMeaning.PREMIUM,
  },
  [PointsReason.LIST_ORDER]: {
    label: () => t.channel_points_reason_list_order(),
    hint: () => t.channel_points_reason_list_order_hint(),
    icon: IconName.LIST_ORDERED,
    meaning: BadgeMeaning.LABEL,
  },
  [PointsReason.MILESTONE_REACHED]: {
    label: () => t.channel_points_reason_milestone_reached(),
    hint: () => t.channel_points_reason_milestone_reached_hint(),
    icon: IconName.TARGET,
    meaning: BadgeMeaning.LABEL,
  },
  [PointsReason.FOLLOWED]: {
    label: () => t.channel_points_reason_followed(),
    hint: () => t.channel_points_reason_followed_hint(),
    icon: IconName.HEART_FILLED,
    meaning: BadgeMeaning.LABEL,
  },
} satisfies Partial<Record<PointsReason, PointsReasonViewType>>;

export type SharedPointsReasonType = keyof typeof SHARED_POINTS_REASONS;

// ! A reason the platform tells by a badge of its own (`PointsReasonBadge`) has no label.
export type LabelledPointsReasonType = Exclude<PointsReason, PlatformBadgedReasonType>;

export const POINTS_REASONS: Record<LabelledPointsReasonType, PointsReasonViewType> = {
  ...PLATFORM_POINTS_REASONS,
  ...SHARED_POINTS_REASONS,
};

export const isLabelledReason = (reason: PointsReason): reason is LabelledPointsReasonType =>
  Object.hasOwn(POINTS_REASONS, reason);
