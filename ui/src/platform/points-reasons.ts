import type { PointsReason } from "../lib/bindings/PointsReason";
import type { PointsReasonViewType, SharedPointsReasonType } from "../lib/points/points-reasons";

// ! Kick has no support channel: every reason has its label.
export type PlatformBadgedReasonType = never;

// ! Kick has no watch streak: every reason is a shared one.
export const PLATFORM_POINTS_REASONS: Record<
  Exclude<PointsReason, SharedPointsReasonType>,
  PointsReasonViewType
> = {};
