import type { Component } from "svelte";

import MilestoneReachedBadge from "../components/account/points/MilestoneReachedBadge.svelte";
import { streamerView } from "../lib/accounts/streamer-view.utils";
import type {
  StreamerBadgePropsType,
  StreamerListNotePropsType,
} from "../lib/accounts/streamer-slots.types";
import { MilestoneKind } from "../lib/bindings/MilestoneKind";
import { PointsPause } from "../lib/bindings/PointsPause";
import { PointsReason } from "../lib/bindings/PointsReason";
import { PointsRule } from "../lib/bindings/PointsRule";
import { points } from "../lib/format.utils";
import { t } from "../lib/i18n/i18n.svelte";
import { IconName } from "../lib/icons.constants";
import type { MilestoneKindSpecType } from "../lib/points/milestones.utils";
import { BALANCE_RULE } from "../lib/points/balance-rule";
import { subscriberPriorityHint } from "../lib/points/points.utils";
import type {
  PointsFallbackViewType,
  PointsRuleViewType,
  PointsSupportViewType,
} from "../lib/points/viewing-order";
import { SUB_POINTS_MULTIPLIERS } from "./platform.constants";

// ! Kick has no watch streak to put at risk: a streamer row takes only the shared badges and its milestones.
export const PLATFORM_STREAMER_BADGES: Component<StreamerBadgePropsType>[] = [
  MilestoneReachedBadge,
];

// ! Kick counts no limit over the channel list: nothing in its header.
export const PLATFORM_STREAMER_LIST_NOTES: Component<StreamerListNotePropsType>[] = [];

export const PLATFORM_POINTS_PAUSE_HINTS: Record<PointsPause, () => string> = {
  [PointsPause.DROPS_SESSION]: () => t.badge_hint_points_paused_drops(),
  [PointsPause.EXCLUDED]: () => t.badge_hint_points_paused_excluded(),
  [PointsPause.OWN_CHANNEL]: () => t.own_channel_reason(),
  [PointsPause.POINTS_OFF]: () => t.ev_points_paused_off_short(),
};

// ! Kick has no DropsAlerts support: no block under a streamer row.
export const PLATFORM_STREAMER_FOOTERS: Component<StreamerBadgePropsType>[] = [];

// ! Kick tells no per-channel streak: a milestone follows the channel points alone.
export const PLATFORM_MILESTONE_KINDS: Record<MilestoneKind, MilestoneKindSpecType> = {
  [MilestoneKind.POINTS]: {
    label: () => t.milestone_kind_points(),
    icon: IconName.CHANNEL_POINTS,
    max: (limits) => limits.milestone_points_max,
    current: (view) => view.points.balance,
    written: points,
    title: (value) => t.milestone_value_points({ points: value }),
  },
};

// ! The viewing order's rules, each with the setting that switches it when it has one. Kick has no
// watch streak.
export const PLATFORM_POINTS_RULES: Record<PointsRule, PointsRuleViewType> = {
  [PointsRule.GOAL]: {
    reasons: [PointsReason.GOAL],
    title: () => t.channel_points_reason_goal(),
    info: () => t.channel_points_goal_priority_info(),
    text: () => t.channel_points_goal_priority_hint(),
    summary: () => t.channel_points_reason_goal(),
    toggle: {
      on: (settings) => settings.channel_points.goal_priority,
      set: (settings, on) => (settings.channel_points.goal_priority = on),
    },
    takes: (account, login) => streamerView(account, login)?.goal_pending === true,
  },
  [PointsRule.SUBSCRIBED]: {
    reasons: [PointsReason.SUBSCRIBED],
    title: () => t.channel_points_subscriber_priority(),
    text: () => subscriberPriorityHint(SUB_POINTS_MULTIPLIERS),
    summary: () => t.channel_points_order_subscriptions(),
    toggle: {
      on: (settings) => settings.channel_points.subscriber_priority,
      set: (settings, on) => (settings.channel_points.subscriber_priority = on),
    },
    takes: (account, login) => streamerView(account, login)?.points.subscribed === true,
  },
  [PointsRule.BALANCE]: BALANCE_RULE,
  [PointsRule.LIST_ORDER]: {
    reasons: [PointsReason.LIST_ORDER],
    title: null,
    text: () => t.farm_viewing_list_order(),
    summary: () => t.channel_points_order_list(),
    toggle: null,
    takes: () => true,
  },
  [PointsRule.MILESTONE_REACHED]: {
    reasons: [PointsReason.MILESTONE_REACHED],
    title: null,
    text: () => t.farm_viewing_milestone(),
    summary: null,
    toggle: null,
    takes: (account, login) => (streamerView(account, login)?.milestones_reached.length ?? 0) > 0,
  },
};

// ! Kick has no DropsAlerts support channel.
export const PLATFORM_POINTS_SUPPORT: PointsSupportViewType | null = null;

export const PLATFORM_POINTS_FALLBACK: PointsFallbackViewType = {
  reasons: [PointsReason.FOLLOWED],
  title: () => t.channel_points_follows_enabled(),
  text: () => t.channel_points_follows_hint(),
  toggle: {
    on: (settings) => settings.channel_points.follows.enabled,
    set: (settings, on) => (settings.channel_points.follows.enabled = on),
  },
  takes: () => false,
  options: null,
};
