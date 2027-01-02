import { demoBetLoss, demoNewStrategy, demoStrategyResults } from "./demo-betting";
import { DEMO_FOLLOWED_CHANNELS, demoFollowSync } from "./demo-follow-sync";
import { AccountStatus } from "../bindings/AccountStatus";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { CampaignProgressType } from "../bindings/CampaignProgressType";
import type { CampaignType } from "../bindings/CampaignType";
import { CampaignStatus } from "../bindings/CampaignStatus";
import type { DropStateType } from "../bindings/DropStateType";
import type { EventContextType } from "../bindings/EventContextType";
import type { EventCategory } from "../bindings/EventCategory";
import { EventKind } from "../bindings/EventKind";
import type { GamificationViewType } from "../bindings/GamificationViewType";
import { InstallKind } from "../bindings/InstallKind";
import { MinerKind } from "../bindings/MinerKind";
import { PointsPause } from "../bindings/PointsPause";
import { SlotsMode } from "../bindings/SlotsMode";
import { PointsReason } from "../bindings/PointsReason";
import type { PointsStateType } from "../bindings/PointsStateType";
import { QueueBlock } from "../bindings/QueueBlock";
import { QueueReason } from "../bindings/QueueReason";
import type { QueueItemType } from "../bindings/QueueItemType";
import type { SlotViewType } from "../bindings/SlotViewType";
import type { SnapshotType } from "../bindings/SnapshotType";
import type { StreakViewType } from "../bindings/StreakViewType";
import { StreakDayState } from "../bindings/StreakDayState";
import type { StreamerViewType } from "../bindings/StreamerViewType";
import type { TimedDropType } from "../bindings/TimedDropType";
import { VaultMode } from "../bindings/VaultMode";
import { ExclusionList } from "../bindings/ExclusionList";
import { ExclusionSide } from "../bindings/ExclusionSide";
import type { LeftOutCampaignType } from "../bindings/LeftOutCampaignType";
import { LeftOutReason } from "../bindings/LeftOutReason";
import { HOUR_MS } from "../time/time.constants";
import { gameExcludedIn } from "../accounts/game-exclusion.utils";
import { campaignIgnored, excludedWords } from "../accounts/exclusions.utils";
import { CAMPAIGN_PAGE_SIDES } from "../../platform/exclusions";
import { demoNewStreamer, emptyAccountExtras, realChannelType } from "./demo-fixtures";
import { realChannel } from "./demo-accounts";
import { demoOnlyExcluded, demoWatchable } from "./demo-channel-breaks";
import {
  addJournalEvent,
  campaignChannel,
  campaignChannels,
  campaignContext,
} from "./demo-journal";
import {
  CORE_LIMITS,
  type DemoAccountType,
  type PointsSlotType,
  demo,
  iso,
  now,
} from "./demo-state";
import { type FarmedCampaignType, scenarioCatalogView, scenarioRescues } from "./demo-scenarios";
import { demoAccountState } from "./demo-account-state";
import { SITE } from "../partners.constants";
import { farmsCampaigns, farmsPoints } from "../accounts/farm-switches";

// ! The exclusion of the account's that leaves a campaign of the catalogue out, looked for in the
// core's order: the campaign ignored, its game, a word of its names, then its channels.
const exclusionsOf = (
  account: DemoAccountType,
): ((campaign: CampaignType) => ExclusionList | null) => {
  const { exclusions } = account.settings;
  const words = excludedWords(exclusions, CAMPAIGN_PAGE_SIDES).map((word) => word.toLowerCase());

  return (campaign) => {
    if (campaignIgnored(exclusions, campaign.id)) {
      return ExclusionList.IGNORED;
    }

    if (campaign.categories.some((category) => gameExcludedIn(account.settings, category))) {
      return ExclusionList.CATEGORY;
    }

    const names = [campaign.name, ...campaign.drops.map((drop) => drop.name)].map((name) =>
      name.toLowerCase(),
    );

    if (words.some((word) => names.some((name) => name.includes(word)))) {
      return ExclusionList.WORD;
    }

    return demoOnlyExcluded(account, campaign.allowed_channels) ? ExclusionList.CHANNEL : null;
  };
};

const minedCampaigns = (account: DemoAccountType): CampaignType[] => {
  const exclusionOf = exclusionsOf(account);

  return demo.catalogCampaigns.filter((campaign) => exclusionOf(campaign) === null);
};

// ! Each one after every queued campaign the catalogue lists before it, as the core places them.
const leftOutFor = (account: DemoAccountType, queue: QueueItemType[]): LeftOutCampaignType[] => {
  const exclusionOf = exclusionsOf(account);
  const places = new Map(queue.map((item, index) => [item.campaign_id, index + 1]));
  let position = 0;

  return demo.catalogCampaigns.flatMap((campaign) => {
    const list = exclusionOf(campaign);

    position = Math.max(position, places.get(campaign.id) ?? 0);

    return list === null
      ? []
      : [
          {
            campaign_id: campaign.id,
            reason: list === ExclusionList.IGNORED ? LeftOutReason.IGNORED : LeftOutReason.FILTERED,
            excluded_by: { list, side: ExclusionSide.DROPS },
            position,
          },
        ];
  });
};

// ! The first campaign the account still mines, its first unclaimed drop.
export const firstUnclaimedDrop = (
  account: DemoAccountType,
): { campaign: CampaignType; drop: TimedDropType } | null => {
  for (const campaign of minedCampaigns(account)) {
    if (campaign.status !== CampaignStatus.ACTIVE) {
      continue;
    }

    const drop = campaign.drops.find((candidate) => !candidate.claimed);

    if (drop) {
      return { campaign, drop };
    }
  }

  return null;
};

const buildAccountProgress = (): CampaignProgressType[] =>
  demo.catalogCampaigns.map((campaign) => ({
    id: campaign.id,
    linked: campaign.linked,
    connect_url: campaign.connect_url,
    in_inventory: campaign.drops.every((drop) => drop.claimed),
    drops: campaign.drops.map((drop): DropStateType => ({
      id: drop.id,
      // ! The demo ticks fractions of a minute; the miner only ever sends whole ones.
      current_minutes: Math.floor(drop.current_minutes),
      instance_id: drop.instance_id,
      claimed: drop.claimed,
      claimable:
        !drop.claimed &&
        drop.instance_id !== undefined &&
        drop.current_minutes >= drop.required_minutes,
      preconditions_met: drop.preconditions_met,
    })),
  }));

const campaignRemainingMinutes = (campaign: CampaignType): number =>
  campaign.drops.reduce(
    (sum, drop) => sum + Math.max(0, drop.required_minutes - Math.floor(drop.current_minutes)),
    0,
  );

// ! The campaign the account farms now, as the scenario that rescues it reads it.
export const farmedCampaign = (account: DemoAccountType): FarmedCampaignType | null => {
  const campaign = firstUnclaimedDrop(account)?.campaign;

  return campaign ? { campaign, remainingMinutes: campaignRemainingMinutes(campaign) } : null;
};

// ! The rescued campaign is of a lower row than the ones it passes.
const rescuedReason = (rescued: boolean): QueueReason =>
  rescued ? QueueReason.LINKED : QueueReason.PRIORITY_CATEGORIES;

const queueFor = (account: DemoAccountType): QueueItemType[] => {
  const current = firstUnclaimedDrop(account);
  const rescues = scenarioRescues(account);

  return minedCampaigns(account)
    .filter((campaign) => campaign.status === CampaignStatus.ACTIVE)
    .map((campaign, index): QueueItemType => ({
      campaign_id: campaign.id,
      name: campaign.name,
      category: campaign.category,
      reason: rescues
        ? rescuedReason(current?.campaign.id === campaign.id)
        : index === 0
          ? QueueReason.PRIORITY_CATEGORIES
          : QueueReason.LINKED,
      rescued: (rescues && current?.campaign.id === campaign.id) || undefined,
      followed_channel:
        (account.settings.drops.followed_first && current?.campaign.id === campaign.id) ||
        undefined,
      live_channels: campaign.live_channels.length,
      remaining_minutes: campaignRemainingMinutes(campaign),
      ends_at: campaign.ends_at,
      linked: campaign.linked ?? null,
      blocked:
        current?.campaign.id === campaign.id
          ? undefined
          : campaign.live_channels.length === 0
            ? QueueBlock.NO_LIVE_CHANNEL
            : demoOnlyExcluded(
                  account,
                  campaign.live_channels.map(({ login }) => login),
                )
              ? QueueBlock.EXCLUDED_CHANNELS
              : rescues
                ? QueueBlock.RESCUE_FIRST
                : QueueBlock.ONE_CAMPAIGN_AT_A_TIME,
    }));
};

const dropSlot = (account: DemoAccountType): SlotViewType | null => {
  if (account.status !== AccountStatus.MINING || !farmsCampaigns(account.settings)) {
    return null;
  }

  const current = firstUnclaimedDrop(account);

  if (!current) {
    return null;
  }

  return {
    channel: campaignChannel(account, current.campaign),
    purpose: { kind: "DROP", campaign_id: current.campaign.id, drop_id: current.drop.id },
    miner: MinerKind.DROPS,
    since: iso(now() - 6 * 60_000),
    drop: {
      campaign_id: current.campaign.id,
      campaign_name: current.campaign.name,
      category: current.campaign.category.name,
      drop_id: current.drop.id,
      drop_name: current.drop.name,
      current_minutes: Math.floor(current.drop.current_minutes),
      required_minutes: current.drop.required_minutes,
      image_url: current.drop.benefits[0]?.image_url,
    },
    replaceable: campaignChannels(account, current.campaign).length > 1,
  };
};

// ! A channel points goal of the user's not reached yet, as the core counts one under way.
const goalPending = (account: DemoAccountType, login: string, balance: number): boolean =>
  account.settings.channel_points.streamers.some(
    (streamer) =>
      streamer.login === login &&
      streamer.milestones.some((milestone) => balance < milestone.value),
  );

const pointsLogins = (account: DemoAccountType): string[] =>
  account.settings.channel_points.streamers
    .map(({ login }) => login)
    .filter((login) => demoWatchable(account, { id: realChannel(login).id, login }));

const pointsSlotView = (account: DemoAccountType, slot: PointsSlotType): SlotViewType => {
  const real = realChannel(slot.login);
  const subscribed = account.subscribedTo.has(slot.login);
  const balance = account.pointsBalance[slot.login] ?? 0;
  const goal =
    account.settings.channel_points.goal_priority && goalPending(account, slot.login, balance);
  const points: PointsStateType = {
    balance,
    enabled: true,
    earned_session: 0,
    subscribed,
  };

  return {
    channel: realChannelType(real, { live: true }),
    purpose: {
      kind: "POINTS",
      reason: goal
        ? PointsReason.GOAL
        : subscribed
          ? PointsReason.SUBSCRIBED
          : account.settings.channel_points.balance_priority
            ? PointsReason.BALANCE
            : PointsReason.LIST_ORDER,
    },
    miner: MinerKind.POINTS,
    since: iso(now() - 20 * 60_000),
    points,
    replaceable: pointsLogins(account).length > slotsModeCapacity(account),
  };
};

const slotsFor = (account: DemoAccountType): SlotViewType[] => {
  if (account.status !== AccountStatus.MINING) {
    return [];
  }

  const drop = dropSlot(account);

  // ! Like the core: a mined campaign's channel is watched alone.
  if (drop) {
    return [drop];
  }

  if (!farmsPoints(account.settings)) {
    return [];
  }

  return pointsLogins(account)
    .slice(0, slotsModeCapacity(account))
    .map((login) => pointsSlotView(account, { login }));
};

const streamersFor = (account: DemoAccountType): StreamerViewType[] => {
  const slots = slotsFor(account);
  const watching = new Set(
    slots.filter((slot) => slot.purpose.kind === "POINTS").map((slot) => slot.channel.login),
  );
  // ! Like the core: while a campaign is mined, the streamers the free channels would take are paused.
  const paused = new Set(
    slots.some((slot) => slot.purpose.kind === "DROP")
      ? pointsLogins(account).slice(0, Math.max(0, slotsModeCapacity(account) - slots.length))
      : [],
  );

  return account.settings.channel_points.streamers.map((streamer) => {
    const isPaused = paused.has(streamer.login);
    const balance = account.pointsBalance[streamer.login] ?? 0;
    const synced = DEMO_FOLLOWED_CHANNELS.find((channel) => channel.login === streamer.login);

    return {
      login: streamer.login,
      channel: synced ?? realChannelType(realChannel(streamer.login), { live: true }),
      points: {
        balance,
        enabled: streamer.enabled,
        earned_session: 0,
        subscribed: account.subscribedTo.has(streamer.login),
      },
      watching: watching.has(streamer.login),
      paused: isPaused ? PointsPause.DROPS_SESSION : undefined,
      milestones_reached: [],
      bet_loss: demoBetLoss(account.id, account.settings.channel_points, streamer.login),
      goal_pending: goalPending(account, streamer.login, balance),
    };
  });
};

const STREAK_WEEK_DAYS = 7;
const STREAK_WARNING_HOURS = 3;

// ! Like the core's `streak_view`: Kick's day ends at midnight UTC, its week starts every 7 days.
const demoStreak = (account: DemoAccountType): StreakViewType | undefined => {
  if (account.streakDays === 0) {
    return undefined;
  }

  const dayEndsAt = new Date(now()).setUTCHours(24, 0, 0, 0);
  const today = account.streakDays + (account.streakToday ? 0 : 1);
  const first = today - ((today - 1) % STREAK_WEEK_DAYS);
  const daily = account.challenges.find((challenge) => challenge.is_daily);
  const stateOf = (day: number): StreakDayState => {
    if (day <= account.streakDays) {
      return StreakDayState.KEPT;
    }

    return day === today ? StreakDayState.TODAY : StreakDayState.COMING;
  };

  return {
    days: account.streakDays,
    week: Array.from({ length: STREAK_WEEK_DAYS }, (_, index) => ({
      number: first + index,
      state: stateOf(first + index),
    })),
    recharges: account.recharges,
    today_done: account.streakToday,
    ...(!account.streakToday && daily && { minutes_left: daily.threshold - daily.progress }),
    warn_at: iso(dayEndsAt - STREAK_WARNING_HOURS * HOUR_MS),
    day_ends_at: iso(dayEndsAt),
  };
};

const gamificationFor = (account: DemoAccountType): GamificationViewType => ({
  level: account.level,
  progress_xp: account.progressXp,
  xp_to_next_level: account.xpToNextLevel - account.progressXp,
  total_xp: account.totalXp,
  streak_days: account.streakDays,
  streak: demoStreak(account),
  challenges: account.challenges,
});

// ! Like the core's `AccountSettings::slots`: a single channel never gives room for two.
const slotsModeCapacity = (account: DemoAccountType): number =>
  account.settings.slots_mode === SlotsMode.SINGLE_CHANNEL ? 1 : 2;

// ! Like the core: a mined campaign's channel is the only one the account may watch.
const slotsAndCapacity = (
  account: DemoAccountType,
): Pick<AccountSnapshotType, "slots" | "capacity"> => {
  const slots = slotsFor(account);
  const mined = slots.some((slot) => slot.purpose.kind === "DROP");

  return { slots, capacity: mined ? slots.length : slotsModeCapacity(account) };
};

const buildAccountSnapshot = (account: DemoAccountType): AccountSnapshotType => {
  const queue = account.status === AccountStatus.MINING ? queueFor(account) : [];

  return {
    id: account.id,
    login: account.login,
    display_name: account.displayName,
    nickname: account.nickname,
    chosen_avatar: account.chosen_avatar,
    source: account.source,
    avatar_url: account.avatarUrl,
    settings: account.settings,
    status: account.status,
    problem: account.problem,
    failing_read: account.failingRead,
    state: demoAccountState(account),
    ...slotsAndCapacity(account),
    queue,
    streamers: streamersFor(account),
    progress: buildAccountProgress(),
    gamification: gamificationFor(account),
    stats: {
      drops_claimed: account.dropsClaimed,
      points_earned: account.pointsEarned,
      minutes_watched: Math.floor(account.minutesWatched),
      predictions_won: 0,
      predictions_lost: 0,
    },
    updated_at: iso(now()),
    inventory_read_at: iso(account.inventoryReadAt),
    ...emptyAccountExtras,
    left_out: leftOutFor(account, queue),
    farm_rows_set_aside: account.rowsSetAside ?? [],
    follow_sync: demoFollowSync(account.id),
    strategy_results: demoStrategyResults(account.settings.channel_points),
    duplicate_elsewhere: account.duplicateElsewhere ?? false,
    // ! Like the core: the journal's last claim per drop (it is oldest first, the last one wins).
    drop_dates: Object.fromEntries(
      demo.journal.flatMap((event) =>
        event.account_id === account.id &&
        event.kind === EventKind.DROP_CLAIMED &&
        event.context.drop_id
          ? [[event.context.drop_id, event.at]]
          : [],
      ),
    ),
  };
};

// ! A copy, as a server's own snapshots are: the demo goes on changing its objects in place, and
// the dashboard compares each snapshot with the one before (`snapshot-share.ts`).
export const buildSnapshot = (): SnapshotType =>
  structuredClone<SnapshotType>({
    version: `${__APP_VERSION__} · demo`,
    install_kind: InstallKind.SERVER,
    star_prompt: demo.starPrompt,
    welcome_done: demo.welcomeDone,
    accounts: demo.accounts.map(buildAccountSnapshot),
    catalog: scenarioCatalogView(demo.catalogMeta),
    settings: demo.globalSettings,
    history_retention_days: 90,
    quiet_window_active: demo.globalSettings.quiet_window.enabled,
    vault: { mode: VaultMode.PASSPHRASE, unlocked: demo.vaultUnlocked },
    recent_events: demo.journal.slice(-30).reverse(),
    import: demo.pendingImport ?? undefined,
    limits: CORE_LIMITS,
    import_default_patch: { proxy: "" },
    new_streamer: demoNewStreamer,
    new_strategy: demoNewStrategy,
    kick_login: {},
    site_account: demo.site_account,
    site_url: SITE.url,
  });

export const push = (): void => demo.listeners?.onSnapshot(buildSnapshot());

export const emit = (
  account: DemoAccountType,
  kind: EventKind,
  category: EventCategory,
  title: string,
  context: EventContextType = {},
): void => {
  const campaign = context.channel
    ? undefined
    : demo.catalogCampaigns.find((candidate) => candidate.id === context.campaign_id);
  const drop = campaign?.drops.find((candidate) => candidate.id === context.drop_id);
  // ! As the core fills an event about a Drop: its name and its reward's picture.
  const dropContext = drop ? { drop_name: drop.name, reward: drop.benefits.at(0)?.image_url } : {};
  const event = addJournalEvent(
    account,
    kind,
    category,
    title,
    campaign ? { ...campaignContext(account, campaign), ...dropContext, ...context } : context,
  );

  demo.listeners?.onEvent(event);
};
