import { BalanceOrder } from "../bindings/BalanceOrder";
import { DEMO_BET_OPTIONS } from "./demo-betting";
import { DropReadyNotice } from "../bindings/DropReadyNotice";
import { FollowSyncInterval } from "../bindings/FollowSyncInterval";
import type { FollowSyncOptionsType } from "../bindings/FollowSyncOptionsType";
import { asOptions } from "../points/follow-sync.utils";
import { BetTiming } from "../bindings/BetTiming";
import { Strategy } from "../bindings/Strategy";
// ! Sample data for the public demo (`npm run build:demo`): invented accounts, public Kick channels,
// never a token or anything else of theirs. Shapes follow the generated bindings;
// `demo-backend.ts` ticks the numbers at runtime.
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import { AutoLock } from "../bindings/AutoLock";
import type { CategoryEntryType } from "../bindings/CategoryEntryType";
import type { ChallengeViewType } from "../bindings/ChallengeViewType";
import type { ChannelType } from "../bindings/ChannelType";
import { ClockFormat } from "../bindings/ClockFormat";
import { CloseAction } from "../bindings/CloseAction";
import { DateFormat } from "../bindings/DateFormat";
import { FarmRowKind } from "../bindings/FarmRowKind";
import { FarmSort } from "../bindings/FarmSort";
import type { GlobalSettingsType } from "../bindings/GlobalSettingsType";
import { MilestoneStep } from "../bindings/MilestoneStep";
import { SummaryFormat } from "../bindings/SummaryFormat";
import { SummaryStyle } from "../bindings/SummaryStyle";
import { NotificationMode } from "../bindings/NotificationMode";
import { HistoryRetention } from "../bindings/HistoryRetention";
import { PointsRule } from "../bindings/PointsRule";
import { SlotPurposeKind } from "../bindings/SlotPurposeKind";
import { SlotsMode } from "../bindings/SlotsMode";
import { LocalApiReach } from "../bindings/LocalApiReach";
import type { MinerEventType } from "../bindings/MinerEventType";
import type { EventCategory } from "../bindings/EventCategory";
import type { EventContextType } from "../bindings/EventContextType";
import type { EventKind } from "../bindings/EventKind";
import { UpdateInterval } from "../bindings/UpdateInterval";
import type { StreamerSettingsType } from "../bindings/StreamerSettingsType";
import { Language } from "../i18n/i18n.constants";
import { readDemoLocale } from "./demo-locale";
import demoAccountChannels from "./demo-account-channels.json";

// ! The demo's own accounts: invented handles, no Twitch or Kick channel by those names, each
// with a picture drawn from its login (`demo-avatar.ts`). Real channels only ever show as watched
// streamers (`DEMO_REAL_CHANNELS`). A file of their own: the notification previews' export names
// them too (`npm run demo:previews`).
export const DEMO_ACCOUNT_CHANNELS: readonly { login: string; displayName: string }[] =
  demoAccountChannels;

export type RealChannelType = { id: string; login: string; displayName: string; avatarUrl: string };

// ! Real Kick channels, whose avatars on Kick's own CDN (`files.kick.com`) load for real in the
// public demo. Everything beside them (points, viewers, progress) stays fake.
export const DEMO_REAL_CHANNELS: readonly RealChannelType[] = [
  {
    id: "real-xqc",
    login: "xqc",
    displayName: "xQc",
    avatarUrl:
      "https://files.kick.com/images/user/676/profile_image/conversion/931b4e8f-5445-427c-bd82-b473530390cc-fullsize.webp",
  },
  {
    id: "real-adinross",
    login: "adinross",
    displayName: "AdinRoss",
    avatarUrl:
      "https://files.kick.com/images/user/904404/profile_image/conversion/e344be03-aff2-4791-ae5a-22a9ac4cf89a-fullsize.webp",
  },
  {
    id: "real-amouranth",
    login: "amouranth",
    displayName: "Amouranth",
    avatarUrl:
      "https://files.kick.com/images/user/7183419/profile_image/conversion/6fc27ce9-54bf-426b-a903-489bdd808e9b-fullsize.webp",
  },
  {
    id: "real-trainwreckstv",
    login: "trainwreckstv",
    displayName: "Trainwreckstv",
    avatarUrl:
      "https://files.kick.com/images/user/723/profile_image/conversion/87a305ea-3bc8-4e65-8772-9a453e8b9f37-fullsize.webp",
  },
  {
    id: "real-destiny",
    login: "destiny",
    displayName: "Destiny",
    avatarUrl:
      "https://files.kick.com/images/user/1823122/profile_image/conversion/72da0b52-5f20-4ca8-9d36-2b66e72dd094-fullsize.webp",
  },
  {
    id: "real-n3on",
    login: "n3on",
    displayName: "n3on",
    avatarUrl:
      "https://files.kick.com/images/user/1269875/profile_image/conversion/146ebe46-9895-49d9-8083-d416ea340146-fullsize.webp",
  },
  {
    id: "real-kaicenat",
    login: "kaicenat",
    displayName: "KaiCenat",
    avatarUrl:
      "https://files.kick.com/images/user/130035079/profile_image/conversion/profile-fullsize.webp",
  },
] as const;

// ! A real channel (`DEMO_REAL_CHANNELS`) as the slots and streamer list draw it.
export const realChannelType = (
  real: RealChannelType,
  overrides: Partial<Pick<ChannelType, "live" | "viewers" | "category">> = {},
): ChannelType => ({
  id: real.id,
  login: real.login,
  display_name: real.displayName,
  avatar_url: real.avatarUrl,
  live: overrides.live ?? true,
  viewers: overrides.viewers,
  category: overrides.category,
});

export const demoNewStreamer: StreamerSettingsType = {
  login: "",
  enabled: true,
  predictions: {
    enabled: false,
    strategy: Strategy.SMART,
    percentage: 5,
    max_points: 50_000,
    min_points: 10,
    timing: BetTiming.BEFORE_CLOSE,
    delay_seconds: 6,
    timing_percent: 80,
    stealth: false,
    percentage_gap: 20,
    min_bettors: 20,
    ...DEMO_BET_OPTIONS,
  },
  milestones: [],
  virtual_strategies: [],
};

// ! As the core's: what spends channel points is off until it is turned on.
const defaultFollowOptions = (): FollowSyncOptionsType => ({
  ...asOptions(structuredClone(demoNewStreamer)),
});

export const defaultAccountSettings = ({
  proxy = "",
  campaigns = true,
  points = true,
  autoClaim = true,
  priorityCategories = [],
  streamers = [],
}: {
  proxy?: string;
  // ! The master switches: Drops, and channel points.
  campaigns?: boolean;
  points?: boolean;
  autoClaim?: boolean;
  priorityCategories?: CategoryEntryType[];
  streamers?: StreamerSettingsType[];
} = {}): AccountSettingsType => ({
  enabled: true,
  farm: {
    masters: { drops: campaigns },
    rows: Object.values(FarmRowKind).map((kind) => ({
      kind,
      enabled: true,
      pinned_only: false,
      ...(kind === FarmRowKind.UNLINKED && { priority_only: true }),
    })),
    sort: FarmSort.ENDING_SOONEST,
    campaign_order: [],
    pinned_campaign_ids: [],
    priority_categories: priorityCategories,
    skip_unfinishable: true,
    rescue_ending: true,
  },
  drops: {
    auto_claim: autoClaim,
    streamers_first: false,
    followed_first: false,
  },
  channel_points: {
    enabled: points,
    streamers,
    rule_order: [
      PointsRule.GOAL,
      PointsRule.SUBSCRIBED,
      PointsRule.BALANCE,
      PointsRule.LIST_ORDER,
      PointsRule.MILESTONE_REACHED,
    ],
    goal_priority: true,
    subscriber_priority: true,
    balance_priority: false,
    balance_order: BalanceOrder.FEWEST_FIRST,
    prediction_history: false,
    prediction_details: false,
    follow_sync: {
      enabled: false,
      interval: FollowSyncInterval.HOURS6,
      options: defaultFollowOptions(),
      revision: 0,
    },
    follows: { enabled: false },
  },
  exclusions: { ignored: [], categories: [], words: [], channels: [] },
  slots_mode: SlotsMode.ONE_POINTS_CHANNEL,
  single_priority: [SlotPurposeKind.DROP, SlotPurposeKind.POINTS],
  proxy,
  watch_idle_for_xp: true,
  auto_open_cases: true,
  sync_account: true,
});

// ! Minutes of day `now` falls in, for a quiet window that already covers the current instant.
const minutesOfDay = (at: number): number => {
  const date = new Date(at);

  return date.getHours() * 60 + date.getMinutes();
};

export const defaultGlobalSettings = (now = Date.now()): GlobalSettingsType => ({
  language: readDemoLocale() ?? Language.AUTO,
  default_proxy: "",
  account_proxy: "",
  notifications: {
    discord: { enabled: false, webhook_url: "", identity: true },
    telegram: { enabled: false, bot_token: "", chat_id: "" },
    ntfy: { enabled: false, server: "", topic: "", token: "", allow_local: false },
    webhook: { enabled: false, url: "", authorization: "", allow_local: false },
    // ! Neither makes sense in a demo: no real OS notifications, no real version to check for.
    system: false,
    system_update: false,
    browser: false,
    site: {
      badge_obtained: true,
      campaign_finished: true,
      action_needed: true,
      points_gain: true,
      prediction_started: true,
      prediction_ended: true,
      prediction_won: true,
      prediction_lost: true,
    },
    events: {
      drop_claimed: true,
      drop_ready: true,
      drop_progress: false,
      campaign_set_aside: true,
      drop_unlinked: true,
      campaign_unlinked: true,
      prediction_placed: true,
      prediction_result: true,
      betting_stopped: true,
      chat_mention: true,
      stream_online: false,
      stream_offline: false,
      session_expired: true,
      errors: true,
      update_available: true,
      level_up: true,
      reward_claimed: false,
    },
    language: Language.AUTO,
    format: { mode: NotificationMode.NORMAL, show_image: false, templates: {} },
    drop_ready: DropReadyNotice.EACH,
    drop_milestones: { step: MilestoneStep.EVERY25, custom: [50, 90, 100] },
    summary: {
      enabled: true,
      minutes: 21 * 60,
      time_zone: "UTC",
      format: SummaryFormat.PICTURE,
      style: SummaryStyle.APP,
    },
    muted_accounts: [],
  },
  close_action: CloseAction.ASK,
  start_minimized: false,
  keep_awake: { enabled: true, not_on_battery: true },
  interface_scale: 100,
  update_interval: UpdateInterval.HOURS6,
  auto_lock: AutoLock.NEVER,
  time_zone: Intl.DateTimeFormat().resolvedOptions().timeZone,
  date_format: DateFormat.AUTO,
  clock_format: ClockFormat.AUTO,
  history_retention: HistoryRetention.DAYS90,
  // ! A window that already started an hour ago and runs for four more: the demo's own quiet
  // window badge and the two accounts built around it (`emberquill`, `frostvale`) show right away.
  quiet_window: {
    enabled: true,
    start_minutes: (minutesOfDay(now) - 60 + 1440) % 1440,
    end_minutes: (minutesOfDay(now) + 240) % 1440,
    time_zone: Intl.DateTimeFormat().resolvedOptions().timeZone,
  },
  local_api: { enabled: true, port: 8091, reach: LocalApiReach.THIS_COMPUTER },
});

export const demoJournalEvent = (
  id: number,
  at: string,
  accountId: string,
  accountLogin: string,
  kind: EventKind,
  category: EventCategory,
  title: string,
  context: EventContextType = {},
): MinerEventType => ({
  id,
  at,
  account_id: accountId,
  account_login: accountLogin,
  kind,
  category,
  title,
  context,
  silent: false,
});

export const emptyAccountExtras: Pick<
  AccountSnapshotType,
  "left_out" | "other_campaigns" | "refused_claims" | "duplicate_elsewhere"
> = {
  left_out: [],
  other_campaigns: [],
  refused_claims: [],
  duplicate_elsewhere: false,
};

export const demoChallenge = (
  id: string,
  name: string,
  threshold: number,
  progress: number,
  isDaily: boolean,
  endsAt?: string,
): ChallengeViewType => ({
  id,
  name,
  is_daily: isDaily,
  progress,
  threshold,
  in_minutes: true,
  ends_at: endsAt,
  claimable: progress >= threshold,
  claimed_at: undefined,
  last_reward_name: undefined,
  last_reward_rarity: undefined,
  last_reward_image_url: undefined,
});
