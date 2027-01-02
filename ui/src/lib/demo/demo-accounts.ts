import { demoStrategies, demoStrategiesOf, DemoStrategy, type DemoBetsType } from "./demo-betting";
import { AccountSource } from "../bindings/AccountSource";
import { AccountStatus } from "../bindings/AccountStatus";
import type { CampaignType } from "../bindings/CampaignType";
import { ErrorApiMessage } from "../bindings/ErrorApiMessage";
import { SlotsMode } from "../bindings/SlotsMode";
import type { StreamerSettingsType } from "../bindings/StreamerSettingsType";
import {
  DEMO_ACCOUNT_CHANNELS,
  DEMO_REAL_CHANNELS,
  defaultAccountSettings,
  demoChallenge,
  demoNewStreamer,
  type RealChannelType,
} from "./demo-fixtures";
import { demoAvatar } from "./demo-avatar";
import { readDemoUser } from "./demo-user";
import { push } from "./demo-snapshot";
import { type DemoAccountType, demo, now } from "./demo-state";

const usedLogins = new Set<string>();

type DemoAccountChannelType = { login: string; displayName: string; avatarUrl: string };

// ! Past the invented accounts, a numbered name; each one's picture drawn from its login.
const nextAccountChannel = (): DemoAccountChannelType => {
  const free = DEMO_ACCOUNT_CHANNELS.find((channel) => !usedLogins.has(channel.login));
  const channel = free ?? {
    login: `${DEMO_ACCOUNT_CHANNELS[0].login}${usedLogins.size}`,
    displayName: `${DEMO_ACCOUNT_CHANNELS[0].displayName}${usedLogins.size}`,
  };

  usedLogins.add(channel.login);

  return { ...channel, avatarUrl: demoAvatar(channel.login) };
};

// ! "Last known" numbers next to a real channel: never ticked unless the channel is one of an
// account's actively watched points slots.
export const REAL_BALANCE: Record<string, number> = {
  xqc: 48_210,
  adinross: 12_540,
  amouranth: 6_980,
  trainwreckstv: 2_410,
  destiny: 15_320,
  n3on: 900,
  kaicenat: 31_050,
};

export const realChannel = (login: string): RealChannelType =>
  DEMO_REAL_CHANNELS.find((channel) => channel.login === login) ?? DEMO_REAL_CHANNELS[0];

// ! `bets`: the channels each strategy bets on.
const configuredStreamers = (
  watchingLogins: readonly string[],
  bets: DemoBetsType = {},
): StreamerSettingsType[] =>
  watchingLogins.map((login) => ({
    ...demoNewStreamer,
    login,
    strategies: demoStrategiesOf(bets, login),
  }));

type DemoAccountOptionsType = {
  // ! Off: « Farm Drops » off.
  campaigns?: boolean;
  // ! Off: « Farm channel points ».
  points?: boolean;
  autoClaim?: boolean;
  slots?: number;
  watchingLogins?: readonly string[];
  priorityCategoryCount?: number;
  level?: number;
  streakDays?: number;
  // ! Today already counts for the streak.
  streakToday?: boolean;
  recharges?: number;
  journalRich?: boolean;
  // ! The strategies it has, with their channels; none by default.
  bets?: DemoBetsType;
  predictionHistory?: boolean;
};

// ! The catalogue's first games, whatever the fixture holds.
const topPriorityCategories = (
  campaigns: readonly CampaignType[],
  count: number,
): { id?: string; name: string; box_art_url?: string }[] =>
  [...new Map(campaigns.map((campaign) => [campaign.category.id, campaign.category])).values()]
    .slice(0, count)
    .map((category) => ({
      id: category.id,
      name: category.name,
      box_art_url: category.box_art_url,
    }));

export const newAccount = (
  status: AccountStatus,
  options: DemoAccountOptionsType = {},
): DemoAccountType => {
  const channel = nextAccountChannel();
  const login = channel.login;
  const watchingLogins = options.watchingLogins ?? [];
  const slots = options.slots ?? Math.max(1, watchingLogins.length + 1);

  return {
    id: `demo-${login}`,
    login,
    displayName: channel.displayName,
    avatarUrl: channel.avatarUrl,
    source: AccountSource.IMPORTED_TOKEN,
    settings: {
      ...defaultAccountSettings({
        campaigns: options.campaigns ?? true,
        points: options.points ?? true,
        autoClaim: options.autoClaim ?? true,
        priorityCategories: topPriorityCategories(
          demo.catalogCampaigns,
          options.priorityCategoryCount ?? 0,
        ),
        streamers: configuredStreamers(watchingLogins, options.bets),
        strategies: demoStrategies(options.bets ?? {}),
        predictionHistory: options.predictionHistory,
      }),
      slots_mode: slots <= 1 ? SlotsMode.SINGLE_CHANNEL : SlotsMode.ONE_POINTS_CHANNEL,
    },
    status,
    pointsBalance: Object.fromEntries(
      watchingLogins.map((login_) => [login_, REAL_BALANCE[login_] ?? 0]),
    ),
    subscribedTo: new Set(watchingLogins.slice(0, 1)),
    level: options.level ?? 1,
    progressXp: 0,
    xpToNextLevel: 500,
    totalXp: (options.level ?? 1) * 1_200,
    streakDays: options.streakDays ?? 0,
    streakToday: options.streakToday ?? false,
    recharges: options.recharges ?? 0,
    challenges: [
      demoChallenge("demo-challenge-watch", "Watch 60 minutes today", 60, 0, true),
      demoChallenge("demo-challenge-weekly", "Watch 10 hours this week", 600, 0, false),
    ],
    dropsClaimed: 0,
    pointsEarned: 0,
    minutesWatched: 0,
    journalRich: options.journalRich ?? false,
    inventoryReadAt: now(),
  };
};

// ! A window that already started an hour ago and runs four more (`demo-fixtures.ts`): it is
// active right now, and the two accounts built around it reflect that.
const quietWindowEndsAt = (): string => {
  const date = new Date(now());

  date.setHours(date.getHours(), date.getMinutes() + 240, 0, 0);

  return date.toISOString();
};

demo.accounts = [
  newAccount(AccountStatus.MINING, {
    slots: 2,
    watchingLogins: ["kaicenat"],
    priorityCategoryCount: 1,
    level: 14,
    streakDays: 9,
    journalRich: true,
    predictionHistory: true,
  }),
  // ! Bets on `xqc` with its prediction history off: Statistics warns that its predictions are
  // not kept.
  newAccount(AccountStatus.MINING, {
    slots: 1,
    watchingLogins: ["xqc", "n3on"],
    bets: {
      [DemoStrategy.CAREFUL]: ["xqc"],
      [DemoStrategy.BIG_ODDS]: ["n3on"],
      [DemoStrategy.MAJORITY]: ["xqc", "n3on"],
      [DemoStrategy.UNDERDOG]: ["xqc"],
    },
    level: 7,
    journalRich: true,
  }),
  // ! Its « Farm channel points » is off: it farms Drops alone.
  newAccount(AccountStatus.IDLE, {
    slots: 2,
    watchingLogins: ["adinross"],
    autoClaim: false,
    points: false,
    level: 3,
  }),
  newAccount(AccountStatus.PAUSED, { slots: 1, level: 2 }),
  newAccount(AccountStatus.MINING, {
    slots: 1,
    watchingLogins: ["destiny"],
    campaigns: false,
    level: 21,
    streakDays: 32,
    streakToday: true,
    recharges: 1,
    journalRich: true,
  }),
  newAccount(AccountStatus.LOGIN_REQUIRED, { level: 1 }),
];

demo.accounts[3].problem = undefined;
demo.accounts[3].settings = { ...demo.accounts[3].settings, paused_until: quietWindowEndsAt() };
demo.accounts[5].problem = ErrorApiMessage.SESSION_EXPIRED;

// ! The signed-in visitor, if any (`demo-user.ts`): takes over the first account's name and
// avatar only, same-origin, in the browser; the invented accounts otherwise.
void readDemoUser().then((user) => {
  if (!user) {
    return;
  }

  demo.accounts[0].displayName = user.displayName;
  demo.accounts[0].avatarUrl = user.avatarUrl;
  push();
});
