import type { SiteNotificationSettingsType } from "../lib/bindings/SiteNotificationSettingsType";
import { t } from "../lib/i18n/i18n.svelte";

export const PLATFORM_NOTIFY_AFTER_CAMPAIGNS = {
  drop_unlinked: () => t.notify_drop_unlinked(),
  campaign_unlinked: () => t.notify_campaign_unlinked(),
  prediction_placed: () => t.notify_prediction_placed(),
  prediction_result: () => t.notify_prediction_result(),
  betting_stopped: () => t.notify_betting_stopped(),
  chat_mention: () => t.notify_chat_mention(),
};

export const PLATFORM_NOTIFY_AFTER_STREAMS = {};

export const PLATFORM_NOTIFY_LAST = {
  level_up: () => t.notify_level_up(),
  reward_claimed: () => t.notify_reward_claimed(),
};

// ! The site events Kick Miner sends, in the order the Notifications settings list them: Kick has no badges to tell.
export const PLATFORM_SITE_EVENTS: readonly (keyof SiteNotificationSettingsType)[] = [
  "campaign_finished",
  "action_needed",
  "points_gain",
  "prediction_started",
  "prediction_ended",
  "prediction_won",
  "prediction_lost",
];
