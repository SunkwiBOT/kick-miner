import { EventCategory } from "../bindings/EventCategory";
import { EventKind } from "../bindings/EventKind";
import { MinerKind } from "../bindings/MinerKind";
import { t } from "../i18n/i18n.svelte";
import { IconName } from "../icons.constants";
import {
  PLATFORM_EVENT_KIND_LABELS,
  PLATFORM_MINING_TYPE_FILTERS_AFTER_DROPS,
  PLATFORM_MINING_TYPE_FILTERS_AFTER_POINTS,
  PLATFORM_KIND_GROUP_LABELS,
  PLATFORM_CAMPAIGN_MINERS_TEXT,
  PLATFORM_MINER_HINTS,
  PLATFORM_MINER_TEXTS,
} from "../../platform/events";
import { MINING_TYPE_ALL, KindGroup, type MiningTypeFilterType } from "./events.constants";
import { BadgeMeaning } from "../badge-meanings.constants";

export const EVENT_KIND_LABELS: Record<EventKind, () => string> = {
  [EventKind.INFO]: () => t.event_kind_info(),
  [EventKind.ERROR]: () => t.event_kind_error(),
  [EventKind.WATCH_STARTED]: () => t.event_kind_watch_started(),
  [EventKind.WATCH_STOPPED]: () => t.event_kind_watch_stopped(),
  [EventKind.DROP_PROGRESS]: () => t.event_kind_drop_progress(),
  [EventKind.DROP_CLAIMED]: () => t.event_kind_drop_claimed(),
  [EventKind.CAMPAIGN_FINISHED]: () => t.event_kind_campaign_finished(),
  [EventKind.DROP_READY]: () => t.event_kind_drop_ready(),
  [EventKind.CAMPAIGN_READY]: () => t.event_kind_campaign_ready(),
  [EventKind.CAMPAIGN_SET_ASIDE]: () => t.event_kind_campaign_set_aside(),
  [EventKind.CAMPAIGN_RETRIED]: () => t.event_kind_campaign_retried(),
  [EventKind.DROP_UNLINKED]: () => t.event_kind_drop_unlinked(),
  [EventKind.CAMPAIGN_UNLINKED]: () => t.event_kind_campaign_unlinked(),
  [EventKind.POINTS_EARNED]: () => t.event_kind_points_earned(),
  [EventKind.POINTS_SPENT]: () => t.event_kind_points_spent(),
  [EventKind.STREAM_ONLINE]: () => t.event_kind_stream_online(),
  [EventKind.STREAM_OFFLINE]: () => t.event_kind_stream_offline(),
  [EventKind.SESSION_EXPIRED]: () => t.event_kind_session_expired(),
  [EventKind.LOGIN_COMPLETED]: () => t.event_kind_login_completed(),
  [EventKind.LOGIN_REFRESHED]: () => t.event_kind_login_refreshed(),
  [EventKind.UPDATE_AVAILABLE]: () => t.event_kind_update_available(),
  [EventKind.VERSION_UPDATED]: () => t.event_kind_version_updated(),
  [EventKind.PAUSED]: () => t.status_paused(),
  [EventKind.RESUMED]: () => t.event_kind_resumed(),
  ...PLATFORM_EVENT_KIND_LABELS,
};

export const MINING_BADGE_TEXTS: Record<MinerKind, () => string> = {
  [MinerKind.DROPS]: () => t.badge_mining_drops(),
  [MinerKind.POINTS]: () => t.badge_mining_points(),
  ...PLATFORM_MINER_TEXTS,
};

export const MINING_BADGE_HINTS: Record<MinerKind, () => string> = {
  [MinerKind.DROPS]: () => t.badge_hint_mining_drops(),
  [MinerKind.POINTS]: () => t.badge_hint_mining_points(),
  ...PLATFORM_MINER_HINTS,
};

// ! A group of kinds on one badge is the account's campaign sides together.
export const miningBadgeText = (kinds: readonly MinerKind[]): string =>
  kinds.length === 1 ? MINING_BADGE_TEXTS[kinds[0]]() : PLATFORM_CAMPAIGN_MINERS_TEXT();

export type MiningTypeFilterViewType = {
  value: MiningTypeFilterType;
  label: () => string;
  icon?: IconName;
  meaning?: BadgeMeaning;
};

export const MINING_TYPE_FILTERS: MiningTypeFilterViewType[] = [
  { value: MINING_TYPE_ALL, label: () => t.journal_mining_type_all() },
  {
    value: EventCategory.DROPS,
    label: () => t.journal_filter_drops(),
    icon: IconName.GIFT,
    meaning: BadgeMeaning.DROPS,
  },
  ...PLATFORM_MINING_TYPE_FILTERS_AFTER_DROPS,
  {
    value: EventCategory.POINTS,
    label: () => t.journal_filter_points(),
    icon: IconName.CHANNEL_POINTS,
    meaning: BadgeMeaning.POINTS,
  },
  ...PLATFORM_MINING_TYPE_FILTERS_AFTER_POINTS,
  { value: EventCategory.OTHER, label: () => t.journal_filter_other() },
];

export const KIND_GROUP_LABELS: Record<KindGroup, () => string> = {
  [KindGroup.DROPS]: () => t.journal_filter_drops(),
  [KindGroup.POINTS]: () => t.journal_filter_points(),
  [KindGroup.WATCH]: () => t.journal_group_watch(),
  [KindGroup.GENERIC]: () => t.journal_filter_other(),
  [KindGroup.OTHER]: () => t.journal_filter_other(),
  ...PLATFORM_KIND_GROUP_LABELS,
};
