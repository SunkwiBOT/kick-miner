import type { QueueItemType } from "../bindings/QueueItemType";
import { t } from "../i18n/i18n.svelte";
import { strong } from "../text.utils";
import { formatDate } from "../time/time.utils";
import { type CampaignStateViewType, queueReasonView } from "./campaign-states.utils";

// ! What the « Why? » of a row says: the reasons that chose it, then what delays it.
export type WhyType = { reasons: CampaignStateViewType[]; delays: CampaignStateViewType[] };

// ! A queued campaign: the farm list's row that ranks it, then its block (set aside, no live
// channel…), as the queue itself says them.
export const queueWhy = (item: QueueItemType, block: CampaignStateViewType | null): WhyType => ({
  reasons: [queueReasonView(item.reason)],
  delays: item.blocked && block ? [block] : [],
});

export const campaignDates = (startsAt: string | number, endsAt: string | number): string =>
  t.overview_dates({
    start: strong(formatDate(startsAt, true)),
    end: strong(formatDate(endsAt, true)),
  });
