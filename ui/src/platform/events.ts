import { EventCategory } from "../lib/bindings/EventCategory";
import { EventKind } from "../lib/bindings/EventKind";
import type { MinerEventType } from "../lib/bindings/MinerEventType";
import { MinerKind } from "../lib/bindings/MinerKind";
import { KindGroup } from "../lib/events/events.constants";
import type { MiningTypeFilterViewType } from "../lib/events/labels.utils";
import { t } from "../lib/i18n/i18n.svelte";
import { IconName } from "../lib/icons.constants";

export const PLATFORM_EVENT_KIND_LABELS = {
  [EventKind.LEVEL_UP]: () => t.event_kind_level_up(),
  [EventKind.REWARD_CLAIMED]: () => t.event_kind_reward_claimed(),
  [EventKind.MILESTONE_REACHED]: () => t.event_kind_milestone_reached(),
  [EventKind.PREDICTION_PLACED]: () => t.event_kind_prediction_placed(),
  [EventKind.PREDICTION_SKIPPED]: () => t.event_kind_prediction_skipped(),
  [EventKind.PREDICTION_RESULT]: () => t.event_kind_prediction_result(),
  [EventKind.CHAT_MENTION]: () => t.event_kind_chat_mention(),
};

export const PLATFORM_MINER_TEXTS = {
  [MinerKind.LEVEL]: () => t.badge_mining_level(),
};

// ! Kick's only campaign side.
export const PLATFORM_CAMPAIGN_MINERS_TEXT = (): string => t.badge_mining_drops();

export const PLATFORM_MINER_HINTS = {
  [MinerKind.LEVEL]: () => t.badge_hint_mining_level(),
};

export const PLATFORM_MINING_TYPE_FILTERS_AFTER_DROPS: MiningTypeFilterViewType[] = [];

export const PLATFORM_MINING_TYPE_FILTERS_AFTER_POINTS: MiningTypeFilterViewType[] = [
  {
    value: EventCategory.LEVEL,
    label: () => t.journal_filter_level(),
    icon: IconName.STAR_FILLED,
  },
];

export const PLATFORM_KIND_GROUP_LABELS = {
  [KindGroup.LEVEL]: () => t.journal_filter_level(),
};

// ! Order pins each known reason code to a stable stats tone; any other code is hashed into the
// same palette instead of defaulting to one color.
export const PLATFORM_POINTS_REASONS: readonly string[] = [];

export const platformEventIcon: (event: MinerEventType) => IconName | undefined = () => undefined;

export type RedeemedRewardType = { url: string; color: string | undefined };

// ! Kick's points buy no reward the miner redeems: no reward image.
export const redeemedReward: (event: MinerEventType) => RedeemedRewardType | null = () => null;

export const eventRewardPicture: (event: MinerEventType) => string | undefined = () => undefined;
