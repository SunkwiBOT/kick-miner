import { accountName } from "../accounts/account-name";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { MinerKind } from "../bindings/MinerKind";
import type { MinerEventType } from "../bindings/MinerEventType";
import { StopReason } from "../bindings/StopReason";
import { t } from "../i18n/i18n.svelte";
import { campaignsOf } from "../catalogue/catalogue.svelte";
import { campaignPicture, eventGame, tilePicture } from "../catalogue/campaign-picture.utils";
import {
  escapeEmphasis,
  personMarker,
  picturedName,
  plainSentence,
  type SentenceType,
  type TextCategoryType,
  type TextPersonType,
} from "../text.utils";
import { eventText } from "./event-text.utils";

// ! `next`: the channel or the campaign watched instead, by its name; `named` marks it.
type StopTextType = (next: string, named: (name: string) => string) => string;

const STOP_REASONS: Record<StopReason, StopTextType> = {
  [StopReason.STREAM_ENDED]: () => t.ev_stop_stream_ended(),
  [StopReason.STREAM_RESTARTED]: () => t.ev_stop_stream_restarted(),
  [StopReason.LEFT_CATEGORY]: () => t.ev_stop_left_category(),
  [StopReason.LEFT_LIVE_CHANNELS]: () => t.ev_stop_left_live_channels(),
  [StopReason.NOTHING_TO_WATCH]: () => t.ev_stop_nothing_to_watch(),
  [StopReason.LISTED_LIVE]: (next, named) => t.ev_stop_listed_live({ next: named(next) }),
  [StopReason.FOLLOWED_LIVE]: (next, named) => t.ev_stop_followed_live({ next: named(next) }),
  [StopReason.COMES_FIRST]: (next, named) => t.ev_stop_comes_first({ next: named(next) }),
  [StopReason.LEFT_ORDER]: () => t.ev_stop_left_order(),
  [StopReason.SET_ASIDE]: () => t.ev_stop_set_aside(),
  [StopReason.NO_LIVE_CHANNEL]: () => t.ev_stop_no_live_channel(),
  [StopReason.POINTS_DROPS_SESSION]: () => t.ev_stop_points_drops_session(),
  [StopReason.POINTS_EXCLUDED]: () => t.ev_stop_points_excluded(),
  [StopReason.EXCLUDED_CHANNEL]: () => t.ev_stop_excluded_channel(),
  [StopReason.CHANNEL_CHANGED]: () => t.ev_stop_channel_changed(),
  [StopReason.PLAN_CHANGED]: () => t.ev_stop_plan_changed(),
  [StopReason.PAUSED]: () => t.ev_stop_paused(),
  [StopReason.SIGN_IN_REQUIRED]: () => t.ev_stop_sign_in_required(),
  [StopReason.STOPPED]: () => t.ev_stop_stopped(),
};

const stopSentence = (
  { context }: MinerEventType,
  reason: StopReason,
  owner: AccountSnapshotType | undefined,
): SentenceType => {
  const people: TextPersonType[] = [];
  const categories: TextCategoryType[] = [];

  // ! The engine tells what comes next by its name: its picture is the one of the account's own
  // channel or campaign of that name.
  const named = (name: string): string => {
    const channel =
      reason === StopReason.LISTED_LIVE
        ? owner?.streamers.find((view) => view.channel?.display_name === name)?.channel
        : undefined;

    if (channel) {
      return personMarker(
        people.push({ name, avatar: channel.avatar_url, channel: channel.login }) - 1,
      );
    }

    const campaign =
      reason === StopReason.COMES_FIRST && owner
        ? campaignsOf(owner).find((item) => item.name === name)
        : undefined;

    return picturedName(name, tilePicture(campaign && campaignPicture(campaign)), categories);
  };

  return { text: STOP_REASONS[reason](context.next ?? "", named), links: [], people, categories };
};

// ! The parts of an event's detail line, split by « · » where shown (`Parts`).
export const eventDetail = (
  event: MinerEventType,
  owner: AccountSnapshotType | undefined,
): SentenceType[] => {
  const reason = event.context.stop_reason;

  if (reason) {
    return [stopSentence(event, reason, owner)];
  }

  return event.detail ? [plainSentence(escapeEmphasis(event.detail))] : [];
};

export type HistoryViewType = {
  owner: AccountSnapshotType | undefined;
  accountName: string;
  login: string | undefined;
  miner: MinerKind | undefined;
  sentence: SentenceType;
  detail: SentenceType[];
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
    detail: eventDetail(event, owner),
    game: eventGame(event),
  };
};
