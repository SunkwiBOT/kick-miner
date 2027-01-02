import { BetResult } from "../bindings/BetResult";
import type { CampaignType } from "../bindings/CampaignType";
import type { ChannelType } from "../bindings/ChannelType";
import type { EventContextType } from "../bindings/EventContextType";
import { EventCategory } from "../bindings/EventCategory";
import { EventKind } from "../bindings/EventKind";
import { FarmRowKind } from "../bindings/FarmRowKind";
import { MinerKind } from "../bindings/MinerKind";
import { Notice } from "../bindings/Notice";
import { PredictionSkip } from "../bindings/PredictionSkip";
import type { MinerEventType } from "../bindings/MinerEventType";
import { PointsReason } from "../bindings/PointsReason";
import { MINUTE_MS } from "../time/time.constants";
import { demoWatchable } from "./demo-channel-breaks";
import { demoJournalEvent, realChannelType } from "./demo-fixtures";
import { realChannel } from "./demo-accounts";
import { DAY_MS, type DemoAccountType, HOUR_MS, JOURNAL_CAP, demo, iso, now } from "./demo-state";

export const addJournalEvent = (
  account: DemoAccountType,
  kind: EventKind,
  category: EventCategory,
  title: string,
  context: EventContextType = {},
): MinerEventType => {
  const event = demoJournalEvent(
    demo.eventSeq,
    iso(now()),
    account.id,
    account.login,
    kind,
    category,
    title,
    context,
  );

  demo.eventSeq += 1;
  demo.journal.push(event);

  if (demo.journal.length > JOURNAL_CAP) {
    demo.journal = demo.journal.slice(demo.journal.length - JOURNAL_CAP);
  }

  return event;
};

// ! The channel the demo watches a campaign on: its Drops slot shows it, and every event told
// about the campaign names it, as the core does once the slot moved on.
export const campaignChannels = (account: DemoAccountType, campaign: CampaignType): ChannelType[] =>
  campaign.live_channels.filter((channel) => demoWatchable(account, channel));

export const campaignChannel = (account: DemoAccountType, campaign: CampaignType): ChannelType =>
  campaignChannels(account, campaign).at(0) ??
  realChannelType(realChannel(account.login === demo.accounts[0]?.login ? "kaicenat" : "xqc"), {
    live: true,
    category: campaign.category,
  });

export const campaignContext = (
  account: DemoAccountType,
  campaign: CampaignType,
): Pick<EventContextType, "channel" | "channel_name" | "avatar"> => {
  const channel = campaignChannel(account, campaign);

  return { channel: channel.login, channel_name: channel.display_name, avatar: channel.avatar_url };
};

// ! Rich, multi-day Journal and Statistics: generated once, from the accounts already built above,
// so both pages always agree (the Journal's own entries are exactly what Statistics aggregates).
const JOURNAL_SPAN_DAYS = 14;
const WATCH_STEP_MS = 30 * MINUTE_MS;
const WATCH_STEP_POINTS = 60;
// ! Every third campaign of the catalogue reads as claimed over the span, by the rich accounts.
const CLAIMED_CAMPAIGN_EVERY = 3;

type SeededEventType = {
  at: number;
  kind: EventKind;
  category: EventCategory;
  context: EventContextType;
};

// ! The game a demo channel streams: one of the catalogue's, the same at every load.
const channelGame = (login: string): EventContextType => {
  const { category } =
    demo.catalogCampaigns[(login.length + login.charCodeAt(0)) % demo.catalogCampaigns.length];

  return { category: category.name, category_slug: category.slug, art: category.box_art_url };
};

// ! As the core's `watch_minutes_by_streamer`: each account's start-to-stop sessions on a channel,
// cut to `[since, until)`, summed in milliseconds before they become whole minutes.
export const watchMinutesByStreamer = (
  events: readonly MinerEventType[],
  sinceMs: number,
  untilMs: number,
): Map<string, number> => {
  const open = new Map<string, number>();
  const watched = new Map<string, number>();

  for (const event of events) {
    const login = event.context.channel;
    const at = Date.parse(event.at);

    if (!login || at >= untilMs) {
      continue;
    }

    const key = `${event.account_id} ${login}`;

    if (event.kind === EventKind.WATCH_STARTED && !open.has(key)) {
      open.set(key, at);
    } else if (event.kind === EventKind.WATCH_STOPPED && open.has(key)) {
      const from = Math.max(open.get(key) ?? at, sinceMs);

      open.delete(key);

      if (at > from) {
        watched.set(login, (watched.get(login) ?? 0) + at - from);
      }
    }
  }

  return new Map([...watched].map(([login, ms]) => [login, Math.floor(ms / MINUTE_MS)]));
};

// ! A stream on most days, watched from its start to its end with points every half hour: the
// balance ends on the channel's own, and the watch time Statistics sums is these sessions'.
const seedPointsSeries = (account: DemoAccountType, login: string): SeededEventType[] => {
  const channel = realChannel(login);
  const where = {
    channel: login,
    channel_name: channel.displayName,
    avatar: channel.avatarUrl,
    ...channelGame(login),
  };
  type SeededBetType = {
    placedAt: number;
    resultAt: number;
    staked: number;
    result: BetResult;
    won: number;
  };

  const demoSide = ({ result, staked, won }: SeededBetType): { outcome: string; odds: number } =>
    result === BetResult.WIN
      ? { outcome: "Yes", odds: won / staked }
      : { outcome: "No", odds: 1.8 };

  const sessions: {
    start: number;
    end: number;
    steps: number[];
    bets: SeededBetType | null;
  }[] = [];

  for (let day = JOURNAL_SPAN_DAYS; day >= 0; day -= 1) {
    if ((day + login.length) % 4 === 0) {
      continue;
    }

    const start = now() - day * DAY_MS - (3 + ((day * 7 + login.length) % 8)) * HOUR_MS;
    const end = Math.min(now() - MINUTE_MS, start + (2 + (day % 3)) * HOUR_MS);
    const steps: number[] = [];

    for (let at = start + WATCH_STEP_MS; at < end; at += WATCH_STEP_MS) {
      steps.push(at);
    }

    // ! One session in five bets, like a listed streamer's channel points prediction does: a made-up
    // stake and result, deterministic from the day and the channel so a reload shows the same demo.
    const bets =
      steps.length > 1 && (day * 3 + login.length) % 5 === 0
        ? (() => {
            const placedAt = steps[0];
            const resultAt = Math.min(end - 1, placedAt + 20 * MINUTE_MS);
            const staked = 50 * (2 + ((day * 7 + login.length) % 15));
            const roll = (day * 11 + login.length * 3) % 10;
            const result = roll < 5 ? BetResult.WIN : roll < 8 ? BetResult.LOSE : BetResult.REFUND;
            const won = Math.round(staked * (1.3 + (roll % 5) / 10));

            return { placedAt, resultAt, staked, result, won };
          })()
        : null;

    sessions.push({ start, end, steps, bets });
  }

  const earnedSteps = sessions.reduce((sum, session) => sum + session.steps.length, 0);
  const earnedBets = sessions.reduce(
    (sum, session) =>
      sum + (session.bets && session.bets.result !== BetResult.LOSE ? session.bets.won : 0),
    0,
  );
  let balance = Math.max(
    0,
    (account.pointsBalance[login] ?? 0) - earnedSteps * WATCH_STEP_POINTS - earnedBets,
  );

  return sessions.flatMap(({ start, end, steps, bets }) => [
    {
      at: start,
      kind: EventKind.WATCH_STARTED,
      category: EventCategory.POINTS,
      context: { ...where, watch_reason: PointsReason.LIST_ORDER },
    },
    ...steps.map((at) => {
      balance += WATCH_STEP_POINTS;

      return {
        at,
        kind: EventKind.POINTS_EARNED,
        category: EventCategory.POINTS,
        context: { ...where, earned: WATCH_STEP_POINTS, balance },
      };
    }),
    ...(bets
      ? [
          {
            at: bets.placedAt,
            kind: EventKind.PREDICTION_PLACED,
            category: EventCategory.OTHER,
            context: {
              ...where,
              points: bets.staked,
              ...demoSide(bets),
            },
          },
          ...((): SeededEventType[] => {
            const payout = bets.result === BetResult.WIN ? bets.won : bets.staked;

            if (bets.result !== BetResult.LOSE) {
              balance += payout;
            }

            return [
              {
                at: bets.resultAt,
                kind: EventKind.PREDICTION_RESULT,
                category: EventCategory.OTHER,
                context: {
                  ...where,
                  ...demoSide(bets),
                  bet_result: bets.result,
                  staked: bets.staked,
                  points_won: bets.result === BetResult.WIN ? bets.won : undefined,
                  balance,
                },
              },
            ];
          })(),
        ]
      : []),
    { at: end, kind: EventKind.WATCH_STOPPED, category: EventCategory.POINTS, context: where },
  ]);
};

// ! The catalogue's claimed campaigns' drops, each claimed once by a rich account, spread over the span.
const seedClaims = (richAccounts: readonly DemoAccountType[]): MinerEventType[] =>
  demo.catalogCampaigns
    .filter((_, index) => index % CLAIMED_CAMPAIGN_EVERY === CLAIMED_CAMPAIGN_EVERY - 1)
    .flatMap((campaign) => campaign.drops.map((drop) => ({ campaign, drop })))
    .map(({ campaign, drop }, index, all) => {
      const account = richAccounts[index % richAccounts.length];
      const at = now() - ((all.length - index) / all.length) * JOURNAL_SPAN_DAYS * DAY_MS;

      return demoJournalEvent(
        0,
        iso(at),
        account.id,
        account.login,
        EventKind.DROP_CLAIMED,
        EventCategory.DROPS,
        drop.name,
        {
          ...campaignContext(account, campaign),
          campaign_id: campaign.id,
          campaign_name: campaign.name,
          category: campaign.category.name,
          drop_id: drop.id,
          drop_name: drop.name,
        },
      );
    });

// ! Lately, on the first rich account: a campaign of its priority category left out because its
// publisher account is not linked.
const seedUnlinked = ([first]: readonly DemoAccountType[]): MinerEventType[] => {
  const priority = first.settings.farm.priority_categories.at(-1);
  const campaign = demo.catalogCampaigns.find((entry) => entry.category.id === priority?.id);

  return campaign
    ? [
        demoJournalEvent(
          0,
          iso(now() - 3 * HOUR_MS),
          first.id,
          first.login,
          EventKind.CAMPAIGN_UNLINKED,
          EventCategory.DROPS,
          campaign.name,
          {
            campaign_id: campaign.id,
            campaign_name: campaign.name,
            category: campaign.category.name,
            category_slug: campaign.category.slug,
            art: campaign.category.box_art_url,
            farm_row: FarmRowKind.PRIORITY_CATEGORIES,
          },
        ),
      ]
    : [];
};

// ! Lately, on the first rich account: a prediction left alone where an exclusion covers the
// channel, and this device's clock found off by a few minutes.
const seedNotices = ([first]: readonly DemoAccountType[]): MinerEventType[] => {
  const login = Object.keys(first.pointsBalance).at(0);

  if (login === undefined) {
    return [];
  }

  const channel = realChannel(login);

  return [
    demoJournalEvent(
      0,
      iso(now() - 40 * MINUTE_MS),
      first.id,
      first.login,
      EventKind.PREDICTION_SKIPPED,
      EventCategory.POINTS,
      channel.displayName,
      {
        skip: PredictionSkip.EXCLUDED,
        miner: MinerKind.POINTS,
        channel: login,
        channel_name: channel.displayName,
      },
    ),
    demoJournalEvent(
      0,
      iso(now() - 15 * MINUTE_MS),
      first.id,
      first.login,
      EventKind.ERROR,
      EventCategory.OTHER,
      first.login,
      { notice: Notice.CLOCK_SKEW, required: 7 },
    ),
  ];
};

// ! A drop reads as claimed when the seeded journal holds its claim; a catalogue refresh keeps it.
const markJournalClaims = (): void => {
  const claimed = new Set(
    demo.journal.flatMap((event) =>
      event.kind === EventKind.DROP_CLAIMED && event.context.drop_id ? [event.context.drop_id] : [],
    ),
  );

  for (const campaign of demo.catalogCampaigns) {
    for (const drop of campaign.drops) {
      drop.claimed ||= claimed.has(drop.id);
    }
  }
};

// ! Run once the accounts exist: each rich account's totals then match its seeded Journal.
export const seedHistory = (): void => {
  const richAccounts = demo.accounts.filter((account) => account.journalRich);
  const points = richAccounts.flatMap((account) =>
    Object.keys(account.pointsBalance).flatMap((login) =>
      seedPointsSeries(account, login).map((event) =>
        demoJournalEvent(
          0,
          iso(event.at),
          account.id,
          account.login,
          event.kind,
          event.category,
          realChannel(login).displayName,
          event.context,
        ),
      ),
    ),
  );

  demo.journal = [
    ...points,
    ...seedClaims(richAccounts),
    ...seedNotices(richAccounts),
    ...seedUnlinked(richAccounts),
  ]
    .sort((a, b) => Date.parse(a.at) - Date.parse(b.at))
    .map((event, index) => ({ ...event, id: index + 1 }));
  demo.eventSeq = demo.journal.length + 1;
  markJournalClaims();

  for (const account of richAccounts) {
    const own = demo.journal.filter((event) => event.account_id === account.id);

    account.dropsClaimed = own.filter((event) => event.kind === EventKind.DROP_CLAIMED).length;
    account.pointsEarned = own.reduce((sum, event) => sum + (event.context.earned ?? 0), 0);
    account.minutesWatched = [...watchMinutesByStreamer(own, 0, Infinity).values()].reduce(
      (sum, minutes) => sum + minutes,
      0,
    );
  }
};
