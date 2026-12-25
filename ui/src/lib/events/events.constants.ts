import { EventCategory } from "../bindings/EventCategory";
import { EventKind } from "../bindings/EventKind";
import { MinerKind } from "../bindings/MinerKind";
import { IconName } from "../icons.constants";
import { RouteParam } from "../state/routes.constants";
import type { TabGroupType } from "../state/tabs.utils";
import { BadgeMeaning } from "../badge-meanings.constants";

export const EVENT_MEANINGS: Record<EventKind, BadgeMeaning> = {
  [EventKind.INFO]: BadgeMeaning.LABEL,
  [EventKind.ERROR]: BadgeMeaning.ERROR,
  [EventKind.WATCH_STARTED]: BadgeMeaning.LABEL,
  [EventKind.WATCH_STOPPED]: BadgeMeaning.LABEL,
  [EventKind.DROP_PROGRESS]: BadgeMeaning.LABEL,
  [EventKind.DROP_CLAIMED]: BadgeMeaning.DONE,
  [EventKind.CAMPAIGN_FINISHED]: BadgeMeaning.DONE,
  [EventKind.DROP_READY]: BadgeMeaning.ATTENTION,
  [EventKind.CAMPAIGN_READY]: BadgeMeaning.ATTENTION,
  [EventKind.CAMPAIGN_SET_ASIDE]: BadgeMeaning.ATTENTION,
  [EventKind.CAMPAIGN_RETRIED]: BadgeMeaning.LABEL,
  [EventKind.DROP_UNLINKED]: BadgeMeaning.ATTENTION,
  [EventKind.CAMPAIGN_UNLINKED]: BadgeMeaning.ATTENTION,
  [EventKind.POINTS_EARNED]: BadgeMeaning.DONE,
  [EventKind.POINTS_SPENT]: BadgeMeaning.LABEL,
  [EventKind.PREDICTION_PLACED]: BadgeMeaning.LABEL,
  [EventKind.PREDICTION_SKIPPED]: BadgeMeaning.LABEL,
  [EventKind.PREDICTION_RESULT]: BadgeMeaning.LABEL,
  [EventKind.BETTING_STOPPED]: BadgeMeaning.ATTENTION,
  [EventKind.CHAT_MENTION]: BadgeMeaning.LABEL,
  [EventKind.STREAM_ONLINE]: BadgeMeaning.LIVE,
  [EventKind.STREAM_OFFLINE]: BadgeMeaning.OFF,
  [EventKind.SESSION_EXPIRED]: BadgeMeaning.ERROR,
  [EventKind.LOGIN_COMPLETED]: BadgeMeaning.DONE,
  [EventKind.LOGIN_REFRESHED]: BadgeMeaning.DONE,
  [EventKind.UPDATE_AVAILABLE]: BadgeMeaning.NEW,
  [EventKind.VERSION_UPDATED]: BadgeMeaning.DONE,
  [EventKind.PAUSED]: BadgeMeaning.PAUSED,
  [EventKind.RESUMED]: BadgeMeaning.ACTIVE,
  [EventKind.LEVEL_UP]: BadgeMeaning.DONE,
  [EventKind.REWARD_CLAIMED]: BadgeMeaning.DONE,
  [EventKind.MILESTONE_REACHED]: BadgeMeaning.DONE,
};

export const EVENT_ICONS: Record<EventKind, IconName> = {
  [EventKind.INFO]: IconName.BELL,
  [EventKind.ERROR]: IconName.ALERT,
  [EventKind.WATCH_STARTED]: IconName.EYE,
  [EventKind.WATCH_STOPPED]: IconName.EYE_OFF,
  [EventKind.DROP_PROGRESS]: IconName.CLOCK,
  [EventKind.DROP_CLAIMED]: IconName.GIFT,
  [EventKind.CAMPAIGN_FINISHED]: IconName.CHECK,
  [EventKind.DROP_READY]: IconName.GIFT,
  [EventKind.CAMPAIGN_READY]: IconName.GIFT,
  [EventKind.CAMPAIGN_SET_ASIDE]: IconName.CLOCK,
  [EventKind.CAMPAIGN_RETRIED]: IconName.REFRESH,
  [EventKind.DROP_UNLINKED]: IconName.LINK,
  [EventKind.CAMPAIGN_UNLINKED]: IconName.LINK,
  [EventKind.POINTS_EARNED]: IconName.CHANNEL_POINTS,
  [EventKind.POINTS_SPENT]: IconName.CHANNEL_POINTS,
  [EventKind.PREDICTION_PLACED]: IconName.TARGET,
  [EventKind.PREDICTION_SKIPPED]: IconName.MINUS,
  [EventKind.PREDICTION_RESULT]: IconName.TROPHY,
  [EventKind.BETTING_STOPPED]: IconName.PAUSE,
  [EventKind.CHAT_MENTION]: IconName.AT,
  [EventKind.STREAM_ONLINE]: IconName.RADIO,
  [EventKind.STREAM_OFFLINE]: IconName.TV,
  [EventKind.SESSION_EXPIRED]: IconName.LOGOUT,
  [EventKind.LOGIN_COMPLETED]: IconName.LOG_IN,
  [EventKind.LOGIN_REFRESHED]: IconName.REFRESH,
  [EventKind.UPDATE_AVAILABLE]: IconName.IMPORT,
  [EventKind.VERSION_UPDATED]: IconName.CHECK,
  [EventKind.PAUSED]: IconName.PAUSE,
  [EventKind.RESUMED]: IconName.PLAY,
  [EventKind.LEVEL_UP]: IconName.STAR_FILLED,
  [EventKind.REWARD_CLAIMED]: IconName.GIFT,
  [EventKind.MILESTONE_REACHED]: IconName.TARGET,
};

export const MINER_MEANINGS: Record<MinerKind, BadgeMeaning> = {
  [MinerKind.DROPS]: BadgeMeaning.DROPS,
  [MinerKind.POINTS]: BadgeMeaning.POINTS,
  [MinerKind.LEVEL]: BadgeMeaning.LABEL,
};

export const MINER_ICONS: Record<MinerKind, IconName> = {
  [MinerKind.DROPS]: IconName.GIFT,
  [MinerKind.POINTS]: IconName.CHANNEL_POINTS,
  [MinerKind.LEVEL]: IconName.STAR_FILLED,
};

export const MINING_TYPE_ALL = "ALL";

export type MiningTypeFilterType = EventCategory | typeof MINING_TYPE_ALL;

export const MINING_TYPE_PARAM: TabGroupType<MiningTypeFilterType> = {
  param: RouteParam.MINING,
  slugs: {
    [MINING_TYPE_ALL]: "all",
    [EventCategory.DROPS]: "drops",
    [EventCategory.POINTS]: "points",
    [EventCategory.LEVEL]: "level",
    [EventCategory.OTHER]: "other",
  },
};

export enum KindGroup {
  DROPS = "DROPS",
  POINTS = "POINTS",
  LEVEL = "LEVEL",
  WATCH = "WATCH",
  GENERIC = "GENERIC",
  OTHER = "OTHER",
}

export const KIND_GROUPS: { group: KindGroup; kinds: EventKind[]; categories: EventCategory[] }[] =
  [
    {
      group: KindGroup.DROPS,
      kinds: [
        EventKind.DROP_PROGRESS,
        EventKind.DROP_CLAIMED,
        EventKind.CAMPAIGN_FINISHED,
        EventKind.DROP_READY,
        EventKind.CAMPAIGN_READY,
        EventKind.CAMPAIGN_SET_ASIDE,
        EventKind.CAMPAIGN_RETRIED,
        EventKind.DROP_UNLINKED,
        EventKind.CAMPAIGN_UNLINKED,
      ],
      categories: [EventCategory.DROPS],
    },
    {
      group: KindGroup.POINTS,
      kinds: [
        EventKind.POINTS_EARNED,
        EventKind.POINTS_SPENT,
        EventKind.PREDICTION_PLACED,
        EventKind.PREDICTION_SKIPPED,
        EventKind.PREDICTION_RESULT,
        EventKind.BETTING_STOPPED,
        EventKind.CHAT_MENTION,
        EventKind.STREAM_ONLINE,
        EventKind.STREAM_OFFLINE,
        EventKind.MILESTONE_REACHED,
      ],
      categories: [EventCategory.POINTS],
    },
    {
      group: KindGroup.LEVEL,
      kinds: [EventKind.LEVEL_UP, EventKind.REWARD_CLAIMED],
      categories: [EventCategory.LEVEL],
    },
    {
      group: KindGroup.WATCH,
      kinds: [EventKind.WATCH_STARTED, EventKind.WATCH_STOPPED],
      categories: [EventCategory.DROPS, EventCategory.POINTS, EventCategory.LEVEL],
    },
    {
      group: KindGroup.GENERIC,
      kinds: [EventKind.INFO, EventKind.ERROR],
      categories: [
        EventCategory.DROPS,
        EventCategory.POINTS,
        EventCategory.LEVEL,
        EventCategory.OTHER,
      ],
    },
    {
      group: KindGroup.OTHER,
      kinds: [
        EventKind.SESSION_EXPIRED,
        EventKind.LOGIN_COMPLETED,
        EventKind.LOGIN_REFRESHED,
        EventKind.UPDATE_AVAILABLE,
        EventKind.VERSION_UPDATED,
        EventKind.PAUSED,
        EventKind.RESUMED,
      ],
      categories: [EventCategory.OTHER],
    },
  ];

export const POINTS_ROUTINE: ReadonlySet<EventKind> = new Set([
  EventKind.POINTS_EARNED,
  EventKind.POINTS_SPENT,
  EventKind.PREDICTION_SKIPPED,
]);
