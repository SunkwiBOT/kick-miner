import { BetResult } from "../bindings/BetResult";
import { EventKind } from "../bindings/EventKind";
import { FarmRowKind } from "../bindings/FarmRowKind";
import { MinerKind } from "../bindings/MinerKind";
import type { NoBetType } from "../bindings/NoBetType";
import { Notice } from "../bindings/Notice";
import type { CampaignType } from "../bindings/CampaignType";
import type { MinerEventType } from "../bindings/MinerEventType";
import { PointsPause } from "../bindings/PointsPause";
import { PointsReason } from "../bindings/PointsReason";
import { PredictionSkip } from "../bindings/PredictionSkip";
import { PauseReason } from "../bindings/PauseReason";
import { QueueBlock } from "../bindings/QueueBlock";
import { campaignOf, catalogueCampaign } from "../catalogue/catalogue.svelte";
import { reasonLabel } from "./event-reasons.utils";
import { describeCode } from "../errors/errors.utils";
import { number, points } from "../format.utils";
import { t } from "../i18n/i18n.svelte";
import { account } from "../state/app.svelte";
import { coreLimits } from "../state/limits";
import { openCampaignSheet } from "../state/sheets";
import { type ShortLongTextType, WATCH_IDLE_TEXTS } from "./watch-idle.constants";
import { campaignOwnImage } from "../../platform/campaigns";
import { relativeTime } from "../time/time.utils";
import { campaignPicture, tilePicture } from "../catalogue/campaign-picture.utils";
import { textCategory } from "../catalogue/categories.utils";
import {
  categoryMarker,
  escapeEmphasis,
  linkMarker,
  personMarker,
  picturedName,
  strong,
  type LinkTargetType,
  type SentenceType,
  type TextCategoryType,
  type TextLinkType,
  type TextPersonType,
  type TextPictureType,
} from "../text.utils";

const WATCH_POINTS_TEXTS: Record<PointsReason, ShortLongTextType> = {
  [PointsReason.GOAL]: [t.ev_watch_points_goal_short, t.ev_watch_points_goal],
  [PointsReason.SUBSCRIBED]: [t.ev_watch_points_subscribed_short, t.ev_watch_points_subscribed],
  [PointsReason.BALANCE]: [t.ev_watch_points_balance_short, t.ev_watch_points_balance],
  [PointsReason.LIST_ORDER]: [t.ev_watch_points_list_order_short, t.ev_watch_points_list_order],
  [PointsReason.MILESTONE_REACHED]: [
    t.ev_watch_points_milestone_reached_short,
    t.ev_watch_points_milestone_reached,
  ],
  [PointsReason.FOLLOWED]: [t.ev_watch_points_followed_short, t.ev_watch_points_followed],
};

export const noBetReason = (
  { skip, balance, count, required }: Partial<NoBetType>,
  login: string | undefined,
): string | undefined => {
  const amount = (value: number): string => points(value, login);

  switch (skip) {
    case PredictionSkip.PREDICTIONS_OFF:
      return t.ev_no_bet_predictions_off();
    case PredictionSkip.PAUSED:
      return t.ev_no_bet_paused();
    case PredictionSkip.NOT_ENOUGH_POINTS:
      return required !== undefined && balance !== undefined
        ? t.ev_no_bet_not_enough_points({ balance: amount(balance), minimum: amount(required) })
        : t.ev_no_bet_not_enough_points_plain();
    case PredictionSkip.TOO_FEW_BETTORS:
      return required !== undefined && count !== undefined
        ? t.ev_no_bet_too_few_bettors({
            bettors: strong(number(count)),
            minimum: strong(number(required)),
          })
        : t.ev_no_bet_too_few_bettors_plain();
    case PredictionSkip.NO_OUTCOME:
      return t.ev_no_bet_no_outcome();
    case PredictionSkip.FILTERED:
      return t.ev_no_bet_filtered();
    case PredictionSkip.STAKE_TOO_SMALL:
      return t.ev_no_bet_stake_too_small({
        minimum: amount(required ?? coreLimits().bet_stake_min),
      });
    case PredictionSkip.CLOSED_BEFORE_BET_TIME:
      return t.ev_no_bet_closed_before_bet_time();
    case PredictionSkip.BET_REFUSED:
      return t.ev_no_bet_bet_refused();
    case PredictionSkip.EXCLUDED:
      return t.ev_no_bet_excluded();
    case PredictionSkip.TITLE_FILTERED:
      return t.ev_no_bet_title_filtered();
    case PredictionSkip.OUTCOME_NOT_FOUND:
      return t.ev_no_bet_outcome_not_found();
    case PredictionSkip.OUTCOME_AMBIGUOUS:
      return t.ev_no_bet_outcome_ambiguous();
    case PredictionSkip.NO_RULE:
      return t.ev_no_bet_no_rule();
    case PredictionSkip.RULE_NOT_DRAWN:
      return t.ev_no_bet_rule_not_drawn();
    case PredictionSkip.ODDS_TOO_LOW:
      return t.ev_no_bet_odds_too_low();
    case PredictionSkip.LOSS_COUNT_UNREAD:
      return t.ev_no_bet_loss_count_unread();
    case PredictionSkip.NOTHING_TO_WIN:
      return t.ev_no_bet_nothing_to_win();
    case PredictionSkip.LOSS_LIMIT:
      return t.ev_no_bet_loss_limit();
    case PredictionSkip.BET_FAILED:
      return t.ev_no_bet_bet_failed();
    case undefined:
      return undefined;
  }
};

type EventLinkTargetType = LinkTargetType | null;

const foundCampaign = (event: MinerEventType): CampaignType | undefined => {
  const id = event.context.campaign_id;
  const owner = account(event.account_id);

  return id === undefined ? undefined : owner ? campaignOf(owner, id) : catalogueCampaign(id);
};

const campaignSheet = (event: MinerEventType): EventLinkTargetType => {
  const campaign = foundCampaign(event);
  const accountId = account(event.account_id)?.id ?? null;

  return campaign ? { open: () => openCampaignSheet(campaign, accountId) } : null;
};

// ! The picture of a Drop, or of what a case gave, beside its name in the sentence.
const rewardPicture = ({ context }: MinerEventType): TextPictureType | undefined =>
  tilePicture(context.reward);

// ! Beside its Drop, only a picture of its own: its first reward's would be the Drop's again.
const campaignNamePicture = (event: MinerEventType): TextPictureType | undefined => {
  const campaign = foundCampaign(event);
  const image = event.context.drop_name ? campaignOwnImage : campaignPicture;

  return tilePicture(campaign && image(campaign));
};

export type EventTextOptionsType = {
  channelShown: boolean;
  // ! Off where nothing may be a link (a chart's tooltip): each name keeps its picture.
  linked: boolean;
  // ! An event's game stands in its own column (`eventGame`) where the surface
  // has one; anywhere else (a toast, a chart's tooltip) the sentence names it.
  gameShown: boolean;
};

// ! The sentences that name their own account: their row never repeats the account under them.
export const eventNamesAccount = (event: MinerEventType): boolean =>
  event.kind === EventKind.LOGIN_COMPLETED || event.kind === EventKind.LOGIN_REFRESHED;

export const eventText = (
  event: MinerEventType,
  { channelShown, linked, gameShown }: EventTextOptionsType,
): SentenceType => {
  const context = event.context;
  const links: TextLinkType[] = [];
  const people: TextPersonType[] = [];
  const categories: TextCategoryType[] = [];

  const named = (
    label: string | undefined,
    target: EventLinkTargetType,
    picture: TextPictureType | undefined,
  ): string | undefined => {
    if (label === undefined) {
      return undefined;
    }

    return target
      ? linkMarker(links.push({ label, ...target, picture }) - 1)
      : picturedName(label, picture, categories);
  };

  const bold = (value: string | number | undefined): string | undefined =>
    value === undefined ? undefined : strong(typeof value === "number" ? number(value) : value);

  const amount = (value: number): string => points(value, context.channel);

  const campaignTarget = linked ? campaignSheet(event) : null;
  const channelName = context.channel_name ?? context.channel;
  // ! A channel shows as the channel itself: its picture and its link to its page.
  const channel = channelName
    ? personMarker(
        people.push({
          name: channelName,
          avatar: context.avatar,
          channel: (linked && context.channel) || null,
        }) - 1,
      )
    : "";
  const drop = named(context.drop_name, campaignTarget, rewardPicture(event));
  // ! Beside its Drop, a campaign is no second link to the same sheet.
  const campaign = named(
    context.campaign_name,
    drop ? null : campaignTarget,
    campaignNamePicture(event),
  );
  const fallback = escapeEmphasis(event.title);

  const channelOnly = ([short, long]: ShortLongTextType): string =>
    channel ? (channelShown ? short() : long({ channel })) : fallback;

  const pick = <A extends object>(
    [short, long]: [(args: A) => string, (args: A & { channel: string }) => string],
    args: A,
  ): string => (channel ? (channelShown ? short(args) : long({ ...args, channel })) : fallback);

  const text = ((): string => {
    switch (event.kind) {
      case EventKind.WATCH_STARTED:
        if (campaign) {
          return pick([t.ev_watch_drop_short, t.ev_watch_drop], { campaign });
        }

        if (!context.watch_reason) {
          return context.miner === MinerKind.LEVEL
            ? channelOnly(
                context.idle_reason
                  ? WATCH_IDLE_TEXTS[context.idle_reason]
                  : [t.ev_watch_idle_short, t.ev_watch_idle],
              )
            : fallback;
        }

        return channelOnly(WATCH_POINTS_TEXTS[context.watch_reason]);
      case EventKind.WATCH_STOPPED:
        return channelOnly([t.ev_watch_stopped_short, t.ev_watch_stopped]);
      case EventKind.DROP_CLAIMED:
        return drop && campaign ? t.ev_drop_claimed({ drop, campaign }) : fallback;
      case EventKind.DROP_READY:
      case EventKind.CAMPAIGN_READY: {
        const drops = bold(context.count ?? 1) ?? "";
        const time = strong(relativeTime(context.ends_at, new Date(event.at).getTime()));

        if (context.reminder) {
          return drop
            ? t.ev_drop_ready_reminder({ drop, time })
            : t.ev_drops_ready_reminder({ drops, time });
        }

        if (!campaign) {
          return t.ev_drops_ready_many({ drops });
        }

        if (drop) {
          return t.ev_drop_ready({ drop, campaign });
        }

        return event.kind === EventKind.CAMPAIGN_READY
          ? t.ev_campaign_ready({ drops, campaign })
          : t.ev_drops_ready({ drops, campaign });
      }
      case EventKind.CAMPAIGN_FINISHED:
        return campaign ? t.ev_campaign_finished({ campaign }) : fallback;
      case EventKind.CAMPAIGN_SET_ASIDE:
        return campaign && context.set_aside_until && context.required !== undefined
          ? t.ev_campaign_set_aside({
              campaign,
              minutes: bold(context.required) ?? "",
              retryTime: strong(
                relativeTime(context.set_aside_until, new Date(event.at).getTime()),
              ),
            })
          : fallback;
      case EventKind.CAMPAIGN_RETRIED:
        return campaign ? t.ev_campaign_retried({ campaign }) : fallback;
      case EventKind.DROP_UNLINKED:
        return drop && campaign ? t.ev_drop_unlinked({ drop, campaign }) : fallback;
      case EventKind.CAMPAIGN_UNLINKED:
        if (!campaign || context.farm_row !== FarmRowKind.PRIORITY_CATEGORIES) {
          return fallback;
        }

        return gameShown || !context.category
          ? t.ev_campaign_unlinked_priority({ campaign })
          : t.ev_campaign_unlinked_priority_game({
              campaign,
              game: categoryMarker(
                categories.push(
                  textCategory({
                    name: context.category,
                    box_art_url: context.art,
                    slug: context.category_slug,
                  }),
                ) - 1,
              ),
            });
      case EventKind.DROP_PROGRESS:
        if (context.current === undefined || context.required === undefined) {
          return fallback;
        }

        return drop
          ? t.ev_drop_progress({
              drop,
              current: bold(context.current) ?? "",
              required: bold(context.required) ?? "",
            })
          : t.ev_drop_progress_unknown({
              current: bold(context.current) ?? "",
              required: bold(context.required) ?? "",
            });
      case EventKind.ERROR:
        if (context.notice === Notice.BET_FAILED) {
          return channelOnly([t.ev_bet_failed_short, t.ev_bet_failed]);
        }

        if (context.notice === Notice.CLOCK_SKEW && context.required !== undefined) {
          return t.ev_clock_skew({ minutes: bold(context.required) ?? "" });
        }

        if (context.notice === Notice.KEEP_AWAKE_REFUSED) {
          return t.ev_keep_awake_refused();
        }

        if (context.problem) {
          return describeCode(context.problem);
        }

        return drop && context.drop_id && context.status
          ? t.ev_claim_refused({ drop, status: strong(context.status) })
          : fallback;
      case EventKind.POINTS_EARNED: {
        if (context.earned === undefined) {
          return fallback;
        }

        const reason = context.reason;

        return reason !== undefined
          ? pick([t.ev_points_reason_short, t.ev_points_reason], {
              count: context.earned,
              points: amount(context.earned),
              reason: reasonLabel(reason),
            })
          : pick([t.ev_points_short, t.ev_points], {
              count: context.earned,
              points: amount(context.earned),
            });
      }
      case EventKind.POINTS_SPENT: {
        if (context.spent !== undefined) {
          return pick([t.ev_points_spent_short, t.ev_points_spent], {
            count: context.spent,
            points: amount(context.spent),
          });
        }

        if (context.balance === undefined) {
          return fallback;
        }

        return pick([t.ev_points_spent_balance_short, t.ev_points_spent_balance], {
          balance: amount(context.balance),
        });
      }
      case EventKind.PREDICTION_PLACED: {
        if (context.points === undefined) {
          return fallback;
        }

        return pick([t.ev_bet_placed_short, t.ev_bet_placed], {
          count: context.points,
          points: amount(context.points),
          outcome: bold(context.outcome) ?? "",
        });
      }
      case EventKind.PREDICTION_SKIPPED: {
        const reason = noBetReason(context, context.channel);

        return reason ? pick([t.ev_no_bet_short, t.ev_no_bet], { reason }) : fallback;
      }
      case EventKind.BETTING_STOPPED:
        return context.points === undefined
          ? fallback
          : pick([t.ev_betting_stopped_short, t.ev_betting_stopped], {
              points: amount(context.points),
            });
      case EventKind.PREDICTION_RESULT: {
        if (context.bet_result === BetResult.WIN) {
          const won = context.points_won ?? 0;

          return t.ev_bet_won({ count: won, points: amount(won) });
        }

        if (context.bet_result === BetResult.LOSE) {
          const lost = context.staked ?? 0;

          return t.ev_bet_lost({ count: lost, points: amount(lost) });
        }

        if (context.bet_result === BetResult.REFUND) {
          return t.ev_bet_refund();
        }

        return context.staked === undefined
          ? fallback
          : pick([t.ev_bet_unanswered_short, t.ev_bet_unanswered], {
              points: amount(context.staked),
            });
      }
      case EventKind.CHAT_MENTION:
        if (!context.chatter) {
          return fallback;
        }

        return pick([t.ev_chat_mention_short, t.ev_chat_mention], {
          chatter: strong(context.chatter),
        });
      case EventKind.STREAM_ONLINE:
        return channelOnly([t.ev_online_short, t.ev_online]);
      case EventKind.STREAM_OFFLINE:
        return channelOnly([t.ev_offline_short, t.ev_offline]);
      case EventKind.LOGIN_COMPLETED:
        return t.ev_login({ login: strong(context.account_name ?? event.account_login) });
      case EventKind.LOGIN_REFRESHED:
        return t.ev_login_refreshed({
          login: strong(context.account_name ?? event.account_login),
        });
      case EventKind.SESSION_EXPIRED:
        return t.ev_session_expired();
      case EventKind.UPDATE_AVAILABLE:
        return context.version
          ? t.ev_update_available({ version: strong(context.version) })
          : fallback;
      case EventKind.VERSION_UPDATED:
        return context.version && context.previous_version
          ? t.ev_version_updated({
              version: strong(context.version),
              previous: strong(context.previous_version),
            })
          : fallback;
      case EventKind.INFO:
        if (context.notice === Notice.SESSION_VALID_AGAIN) {
          return t.ev_session_valid_again();
        }

        if (
          context.notice === Notice.GOAL_RESUMED &&
          context.balance !== undefined &&
          context.required !== undefined
        ) {
          return pick([t.ev_goal_resumed_short, t.ev_goal_resumed], {
            balance: amount(context.balance),
            goal: amount(context.required),
          });
        }

        if (
          (context.notice === Notice.STREAK_AT_STAKE || context.notice === Notice.REWARD_HELD) &&
          context.count !== undefined &&
          context.ends_at
        ) {
          const days = strong(number(context.count));
          const time = strong(relativeTime(context.ends_at, new Date(event.at).getTime()));

          return context.notice === Notice.STREAK_AT_STAKE
            ? t.ev_streak_at_stake({ days, endTime: time })
            : t.ev_streak_reward_held({ days, claimTime: time });
        }

        if (channel && context.notice === Notice.CHANNEL_GONE) {
          return t.ev_channel_gone({ channel });
        }

        if (campaign && context.queue_block === QueueBlock.NO_LIVE_CHANNEL) {
          return t.ev_campaign_no_live_channel({ campaign });
        }

        if (campaign && context.points_pause === PointsPause.DROPS_SESSION) {
          return pick([t.ev_points_paused_drops_short, t.ev_points_paused_drops], { campaign });
        }

        if (campaign && context.points_pause === PointsPause.EXCLUDED) {
          return pick([t.ev_points_paused_excluded_short, t.ev_points_paused_excluded], {
            campaign,
          });
        }

        if (context.points_pause === PointsPause.POINTS_OFF) {
          return pick([t.ev_points_paused_off_short, t.ev_points_paused_off], {});
        }

        if (context.points_pause === PointsPause.OWN_CHANNEL) {
          return pick([t.ev_own_channel_skipped_short, t.ev_own_channel_skipped], {});
        }

        return campaign && context.queue_block === QueueBlock.ONE_CAMPAIGN_AT_A_TIME
          ? t.ev_campaign_waiting({ campaign })
          : fallback;
      case EventKind.PAUSED:
        if (context.pause_reason === PauseReason.QUIET_WINDOW) {
          return t.ev_paused_quiet_window();
        }

        if (context.pause_reason === PauseReason.UNREADABLE_PROXY) {
          return t.ev_paused_unreadable_proxy();
        }

        if (context.pause_until) {
          return t.ev_paused_scheduled({
            resumeTime: strong(relativeTime(context.pause_until, new Date(event.at).getTime())),
          });
        }

        return t.status_paused();
      case EventKind.RESUMED:
        return t.ev_resumed();
      case EventKind.LEVEL_UP:
        return context.level !== undefined && context.previous_level !== undefined
          ? t.ev_level_up({
              level: bold(context.level) ?? "",
              previous: bold(context.previous_level) ?? "",
            })
          : fallback;
      case EventKind.REWARD_CLAIMED: {
        const challenge = context.challenge_name ?? "";

        return context.reward_name
          ? t.ev_reward_claimed({
              reward: picturedName(context.reward_name, rewardPicture(event), categories),
              challenge: strong(challenge),
            })
          : t.ev_reward_claimed_unknown({ reward: strong(challenge) });
      }
      case EventKind.MILESTONE_REACHED:
        return context.required !== undefined
          ? pick([t.ev_milestone_points_short, t.ev_milestone_points], {
              points: amount(context.required),
            })
          : fallback;
    }
  })();

  return { text, links, people, categories };
};

// ! An event as its toast tells it: one sentence led by the account (its picture inline), the
// names it is about bold, its game with its box art. Kinds that never toast read as in the Journal.
export const eventNotice = (event: MinerEventType): SentenceType => {
  const context = event.context;
  const people: TextPersonType[] = [
    {
      name: context.account_name ?? event.account_login,
      avatar: context.account_avatar,
      channel: null,
    },
  ];
  const categories: TextCategoryType[] = [];
  const links: TextLinkType[] = [];
  const target = campaignSheet(event);
  // ! A campaign or its Drop named in a toast opens the campaign's sheet, its picture beside it.
  const named = (label: string, picture: TextPictureType | undefined): string =>
    target
      ? linkMarker(links.push({ label, ...target, picture }) - 1)
      : picturedName(label, picture, categories);
  const who = personMarker(0);
  const drop = context.drop_name ? named(context.drop_name, rewardPicture(event)) : "";
  const campaign = context.campaign_name
    ? named(context.campaign_name, campaignNamePicture(event))
    : "";

  // ! Its box art is listed only where a sentence names it.
  const gameMarker = (): string =>
    context.category
      ? categoryMarker(
          categories.push(
            textCategory({
              name: context.category,
              box_art_url: context.art,
              slug: context.category_slug,
            }),
          ) - 1,
        )
      : "";

  const text = ((): string | undefined => {
    switch (event.kind) {
      case EventKind.DROP_CLAIMED: {
        if (!drop || !campaign) {
          return undefined;
        }

        const game = gameMarker();

        return game
          ? t.ev_notice_drop_claimed({ account: who, drop, campaign, game })
          : t.ev_notice_drop_claimed_no_game({ account: who, drop, campaign });
      }
      case EventKind.DROP_READY:
      case EventKind.CAMPAIGN_READY: {
        const drops = strong(number(context.count ?? 1));
        const time = strong(relativeTime(context.ends_at, new Date(event.at).getTime()));

        if (context.reminder) {
          return drop
            ? t.ev_notice_drop_ready_reminder({ account: who, drop, time })
            : t.ev_notice_drops_ready_reminder({ account: who, drops, time });
        }

        if (drop && campaign && context.category) {
          return t.ev_notice_drop_ready({ account: who, drop, campaign, game: gameMarker() });
        }

        if (!campaign || drop) {
          return t.ev_notice_drops_ready_many({ account: who, drops });
        }

        return event.kind === EventKind.CAMPAIGN_READY
          ? t.ev_notice_campaign_ready({ account: who, drops, campaign })
          : t.ev_notice_drops_ready({ account: who, drops, campaign });
      }
      case EventKind.DROP_UNLINKED:
        return drop && campaign
          ? t.ev_notice_drop_unlinked({ account: who, drop, campaign })
          : undefined;
      case EventKind.CAMPAIGN_UNLINKED:
        return campaign && context.farm_row === FarmRowKind.PRIORITY_CATEGORIES
          ? t.ev_notice_campaign_unlinked_priority({ account: who, campaign })
          : undefined;
      case EventKind.LOGIN_COMPLETED:
        return t.ev_notice_login({ account: who });
      case EventKind.LOGIN_REFRESHED:
        return t.ev_notice_login_refreshed({ account: who });
      case EventKind.SESSION_EXPIRED:
        return t.ev_notice_session_expired({ account: who });
      default:
        return undefined;
    }
  })();

  return text === undefined
    ? eventText(event, { channelShown: false, linked: false, gameShown: false })
    : { text, links, people, categories };
};
