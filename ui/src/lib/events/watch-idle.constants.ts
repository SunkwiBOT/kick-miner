import { IdleReason } from "../bindings/IdleReason";
import { t } from "../i18n/i18n.svelte";

// ! Beside the channel's own name, or with the name in it.
export type ShortLongTextType = [short: () => string, long: (args: { channel: string }) => string];

// ! Where the channel watched for XP comes from, told alike in the Journal and on the accounts.
export const WATCH_IDLE_TEXTS: Record<IdleReason, ShortLongTextType> = {
  [IdleReason.LISTED]: [t.ev_watch_idle_listed_short, t.ev_watch_idle_listed],
  [IdleReason.FOLLOWED]: [t.ev_watch_idle_followed_short, t.ev_watch_idle_followed],
  [IdleReason.MOST_VIEWED]: [t.ev_watch_idle_most_viewed_short, t.ev_watch_idle_most_viewed],
};
