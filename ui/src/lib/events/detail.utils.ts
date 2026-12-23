import { accountName } from "../accounts/account-name";
import { type RedeemedRewardType, redeemedReward } from "../../platform/events";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { MinerKind } from "../bindings/MinerKind";
import type { MinerEventType } from "../bindings/MinerEventType";
import { StopReason } from "../bindings/StopReason";
import { t } from "../i18n/i18n.svelte";
import {
  type EventPictureType,
  eventCampaignArt,
  eventGame,
} from "../catalogue/campaign-picture.utils";
import { escapeEmphasis, strong, type TextCategoryType } from "../text.utils";
import { type EventTextType, eventText } from "./event-text.utils";

const STOP_REASONS: Record<StopReason, (next: string) => string> = {
  [StopReason.STREAM_ENDED]: () => t.ev_stop_stream_ended(),
  [StopReason.STREAM_RESTARTED]: () => t.ev_stop_stream_restarted(),
  [StopReason.LEFT_CATEGORY]: () => t.ev_stop_left_category(),
  [StopReason.LEFT_LIVE_CHANNELS]: () => t.ev_stop_left_live_channels(),
  [StopReason.LISTED_LIVE]: (next) => t.ev_stop_listed_live({ next: strong(next) }),
  [StopReason.COMES_FIRST]: (next) => t.ev_stop_comes_first({ next: strong(next) }),
  [StopReason.LEFT_ORDER]: () => t.ev_stop_left_order(),
  [StopReason.SET_ASIDE]: () => t.ev_stop_set_aside(),
  [StopReason.NO_LIVE_CHANNEL]: () => t.ev_stop_no_live_channel(),
  [StopReason.POINTS_DROPS_SESSION]: () => t.ev_stop_points_drops_session(),
  [StopReason.POINTS_EXCLUDED]: () => t.ev_stop_points_excluded(),
  [StopReason.PLAN_CHANGED]: () => t.ev_stop_plan_changed(),
  [StopReason.PAUSED]: () => t.ev_stop_paused(),
  [StopReason.SIGN_IN_REQUIRED]: () => t.ev_stop_sign_in_required(),
  [StopReason.STOPPED]: () => t.ev_stop_stopped(),
};

// ! The parts of an event's detail line, split by « · » where shown (`Parts`).
export const eventDetail = (event: MinerEventType): string[] => {
  const reason = event.context.stop_reason;

  if (reason) {
    return [STOP_REASONS[reason](event.context.next ?? "")];
  }

  return event.detail ? [escapeEmphasis(event.detail)] : [];
};

export type HistoryViewType = {
  owner: AccountSnapshotType | undefined;
  accountName: string;
  login: string | undefined;
  miner: MinerKind | undefined;
  sentence: EventTextType;
  reward: RedeemedRewardType | null;
  detail: string[];
  picture: EventPictureType | null;
  game: TextCategoryType | null;
};

export const historyView = (
  event: MinerEventType,
  accounts: AccountSnapshotType[],
): HistoryViewType => {
  const owner = accounts.find((a) => a.id === event.account_id);

  return {
    owner,
    accountName: owner ? accountName(owner) : event.account_login,
    login: event.context.channel,
    miner: event.context.miner,
    sentence: eventText(event, { channelShown: true, linked: true, gameShown: true }),
    reward: redeemedReward(event),
    detail: eventDetail(event),
    picture: eventCampaignArt(event),
    game: eventGame(event),
  };
};
