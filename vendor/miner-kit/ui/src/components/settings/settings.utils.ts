import type { NotificationEventsType } from "../../lib/bindings/NotificationEventsType";
import type { SiteNotificationSettingsType } from "../../lib/bindings/SiteNotificationSettingsType";
import { NotificationTarget } from "../../lib/bindings/NotificationTarget";
import { t } from "../../lib/i18n/i18n.svelte";
import { list } from "../../lib/format.utils";
import { coreLimits } from "../../lib/state/limits";
import { code } from "../../lib/text.utils";
import { PROXY_EXAMPLE } from "../account/account.constants";
import {
  PLATFORM_NOTIFY_AFTER_CAMPAIGNS,
  PLATFORM_NOTIFY_AFTER_STREAMS,
  PLATFORM_NOTIFY_LAST,
} from "../../platform/notifications";

export const proxyHint = (): string =>
  t.settings_proxy_hint({
    example: code(PROXY_EXAMPLE),
    proxySchemes: list(coreLimits().proxy_schemes.map((scheme) => code(`${scheme}://`))),
  });

export const NOTIFY_LABELS: Record<keyof NotificationEventsType, () => string> = {
  drop_claimed: () => t.notify_drop_claimed(),
  drop_ready: () => t.notify_drop_ready(),
  drop_progress: () => t.notify_drop_progress(),
  campaign_set_aside: () => t.notify_campaign_set_aside(),
  ...PLATFORM_NOTIFY_AFTER_CAMPAIGNS,
  stream_online: () => t.notify_stream_online(),
  stream_offline: () => t.notify_stream_offline(),
  ...PLATFORM_NOTIFY_AFTER_STREAMS,
  session_expired: () => t.notify_session_expired(),
  errors: () => t.notify_error(),
  update_available: () => t.notify_update_available(),
  ...PLATFORM_NOTIFY_LAST,
};

export const NOTIFY_KEYS = Object.keys(NOTIFY_LABELS).filter(
  (key): key is keyof NotificationEventsType => key in NOTIFY_LABELS,
);

export const SITE_NOTIFY_LABELS: Record<keyof SiteNotificationSettingsType, () => string> = {
  badge_obtained: () => t.notify_site_badge_obtained(),
  campaign_finished: () => t.notify_site_campaign_finished(),
  action_needed: () => t.notify_site_action_needed(),
  points_gain: () => t.notify_site_points_gain(),
  prediction_started: () => t.notify_site_prediction_started(),
  prediction_ended: () => t.notify_site_prediction_ended(),
  prediction_won: () => t.notify_site_prediction_won(),
  prediction_lost: () => t.notify_site_prediction_lost(),
};

export const TARGET_NAMES: Record<NotificationTarget, () => string> = {
  [NotificationTarget.DISCORD]: () => t.settings_discord(),
  [NotificationTarget.TELEGRAM]: () => t.settings_telegram(),
  [NotificationTarget.WEBHOOK]: () => t.settings_webhook(),
};
