import { BadgeMeaning } from "../lib/badge-meanings.constants";
import { PointsReason } from "../lib/bindings/PointsReason";
import { t } from "../lib/i18n/i18n.svelte";
import { IconName } from "../lib/icons.constants";
import type { PointsReasonViewType, SharedPointsReasonType } from "../lib/points/points-reasons";

// ! Kick has no support channel: every reason has its label.
export type PlatformBadgedReasonType = never;

export const PLATFORM_POINTS_REASONS: Record<
  Exclude<PointsReason, SharedPointsReasonType>,
  PointsReasonViewType
> = {
  [PointsReason.GOAL]: {
    label: () => t.channel_points_reason_goal(),
    hint: () => t.channel_points_reason_goal_hint(),
    icon: IconName.TARGET,
    meaning: BadgeMeaning.REASON,
  },
};
