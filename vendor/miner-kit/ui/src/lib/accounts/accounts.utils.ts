import { AccountState } from "../bindings/AccountState";
import { AccountStatus } from "../bindings/AccountStatus";
import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { QueueBlock } from "../bindings/QueueBlock";
import type { QueueItemType } from "../bindings/QueueItemType";
import { QueueReason } from "../bindings/QueueReason";
import { FarmRowKind } from "../bindings/FarmRowKind";
import type { FarmRowViewType } from "./farm.utils";
import {
  farmNothingHint,
  PLATFORM_FARM_ROWS,
  PLATFORM_QUEUE_BLOCKS,
  singlePointsPriorityHint,
} from "../../platform/farm";
import { loginInPath, PLATFORM_CHANNEL_HOST, PLATFORM_LOGIN_PATTERN } from "../../platform/logins";
import { app } from "../state/app.svelte";
import { accountProblemView } from "./account-problem.utils";
import { formatClock, formatDate, formatShortDateTime, relativeTime } from "../time/time.utils";
import { IconName } from "../icons.constants";
import { t } from "../i18n/i18n.svelte";
import { liveCount, points } from "../format.utils";
import { type LiveTextType, strong, withoutLinks } from "../text.utils";
import { PauseScope } from "./account-state.constants";
import { scheduledPause } from "./account-state.utils";
import { PROXY_CREDENTIALS_MASK } from "./accounts.constants";
import { MinerKind } from "../bindings/MinerKind";
import { campaignSwitches, farmSwitches, farmsNothing, masterLinks } from "./farm-switches";
import { MINING_BADGE_HINTS, miningBadgeText } from "../events/labels.utils";

const STATUS_LABELS: Record<AccountStatus, () => string> = {
  [AccountStatus.STARTING]: () => t.status_starting(),
  [AccountStatus.MINING]: () => t.status_looking(),
  [AccountStatus.IDLE]: () => t.status_idle(),
  [AccountStatus.PAUSED]: () => t.status_paused(),
  [AccountStatus.LOGIN_REQUIRED]: () => t.status_login_required(),
};

const STATUS_HINTS: Record<AccountStatus, (() => string) | null> = {
  [AccountStatus.STARTING]: null,
  [AccountStatus.MINING]: null,
  [AccountStatus.IDLE]: null,
  [AccountStatus.PAUSED]: () => t.badge_hint_paused(),
  [AccountStatus.LOGIN_REQUIRED]: () => t.badge_hint_login_required(),
};

// ! A mining account names what it farms, in its Mining badges' words: each kind its switch turns
// on (« Farm Drops », « Farm badges », « Farm channel points »), whatever its channels are watched
// for right now, and a kind no switch governs while a channel is watched for it. With no channel
// watched yet, it is still looking.
export const activeMiners = (account: AccountSnapshotType): MinerKind[] => {
  if (account.status !== AccountStatus.MINING || account.slots.length === 0) {
    return [];
  }

  const switches = farmSwitches();

  return Object.values(MinerKind).filter((kind) => {
    const own = switches.filter((farmSwitch) => farmSwitch.miner === kind);

    return own.length > 0
      ? own.some((farmSwitch) => farmSwitch.on(account.settings))
      : account.slots.some((slot) => slot.miner === kind);
  });
};

const TOTAL_DIGITS = { drops: 5, points: 7, minutes: 6 };

export const accountTotals = ({ stats }: AccountSnapshotType): LiveTextType[] => [
  liveCount(stats.drops_claimed, TOTAL_DIGITS.drops, (dropCount) =>
    t.accounts_stats_drops({ dropCount }),
  ),
  liveCount(
    stats.points_earned,
    TOTAL_DIGITS.points,
    (pointCount) => t.accounts_stats_points({ pointCount }),
    points,
  ),
  liveCount(stats.minutes_watched, TOTAL_DIGITS.minutes, (watchedMinutes) =>
    t.accounts_stats_minutes({ watchedMinutes }),
  ),
];

// ! One badge for the campaign sides on (« Drops & badges »), then one per other kind.
const minerGroups = (kinds: MinerKind[]): MinerKind[][] => {
  const sides = campaignSwitches().map((farmSwitch) => farmSwitch.miner);
  const campaigns = kinds.filter((kind) => sides.includes(kind));

  return [
    ...(campaigns.length > 0 ? [campaigns] : []),
    ...kinds.filter((kind) => !sides.includes(kind)).map((kind) => [kind]),
  ];
};

export const activeMinerGroups = (account: AccountSnapshotType): MinerKind[][] =>
  minerGroups(activeMiners(account));

export const switchedMinerGroups = (settings: AccountSettingsType): MinerKind[][] => {
  const switches = farmSwitches().filter((farmSwitch) => farmSwitch.on(settings));

  return minerGroups(
    Object.values(MinerKind).filter((kind) => switches.some(({ miner }) => miner === kind)),
  );
};

// ! Every switch off, a running account watches nothing on purpose: it never reads as looking for a channel.
const idleOnPurpose = (account: AccountSnapshotType): boolean =>
  account.status === AccountStatus.MINING && farmsNothing(account.settings);

// ! A pause for a while names its end; one until resumed is the switch alone.
const pausedUntil = (account: AccountSnapshotType, now: number): string | null =>
  account.settings.enabled && scheduledPause(account.settings, now)
    ? (account.settings.paused_until ?? null)
    : null;

export const accountStateLabel = (
  account: AccountSnapshotType,
  state: AccountState,
  now: number,
): string => {
  if (account.status !== AccountStatus.LOGIN_REQUIRED) {
    if (state === AccountState.ERROR) {
      return t.status_error();
    }

    if (state === AccountState.WARNING) {
      return t.status_warning();
    }
  }

  if (state !== AccountState.PAUSED) {
    const groups = activeMinerGroups(account);

    if (groups.length > 0) {
      return groups.map(miningBadgeText).join(" · ");
    }

    return idleOnPurpose(account) ? t.overview_nothing_title() : STATUS_LABELS[account.status]();
  }

  const until = pausedUntil(account, now);

  if (!until) {
    return t.status_paused();
  }

  return t.pause_badge({
    resumeTime: strong(
      formatDate(until, true) === formatDate(now, true)
        ? formatClock(until)
        : formatShortDateTime(until),
    ),
  });
};

export const accountStateHint = (
  account: AccountSnapshotType,
  state: AccountState,
  now: number,
): string | string[] | undefined => {
  if (account.problem && account.status !== AccountStatus.LOGIN_REQUIRED) {
    const { title, text } = accountProblemView(
      account.problem,
      account,
      app.snapshot?.settings.default_proxy ?? "",
      now,
    );

    return title === null ? text : [title, text];
  }

  if (state !== AccountState.PAUSED) {
    const miners = activeMiners(account);

    if (miners.length > 0) {
      return miners.map((kind) => MINING_BADGE_HINTS[kind]());
    }

    return idleOnPurpose(account)
      ? withoutLinks(farmNothingHint(), masterLinks(account.id))
      : STATUS_HINTS[account.status]?.();
  }

  const until = pausedUntil(account, now);

  return until ? t.pause_badge_hint() : t.badge_hint_paused();
};

export const PAUSE_LABELS: Record<PauseScope, () => string> = {
  [PauseScope.ACCOUNT]: () => t.action_pause(),
  [PauseScope.ALL]: () => t.pause_all_label(),
};

export const RESUME_LABELS: Record<PauseScope, () => string> = {
  [PauseScope.ACCOUNT]: () => t.action_resume(),
  [PauseScope.ALL]: () => t.pause_resume_all_label(),
};

// ! A channel's login from what was pasted: its name, `@name`, or an address on the platform.
export const cleanLogin = (value: string): string => {
  const text = value.trim().toLowerCase();
  const at = text.indexOf(PLATFORM_CHANNEL_HOST);

  if (at < 0) {
    return text.replace(/^@+/, "").split("?")[0].replace(/\/+$/, "");
  }

  return loginInPath(
    text
      .slice(at + PLATFORM_CHANNEL_HOST.length)
      .split(/[/?#]/)
      .filter(Boolean),
  );
};

export const normalizeLogin = (input: string): string | null => {
  const login = cleanLogin(input);

  return PLATFORM_LOGIN_PATTERN.test(login) ? login : null;
};

export const splitEntries = (value: string): string[] =>
  value
    .split(/[\s,;]+/)
    .map((entry) => entry.trim())
    .filter(Boolean);

// ! Every reason but `ORDERED` and `PINNED` is the farm row that took the campaign: one text per row.
const byRow = <T>(pick: (row: FarmRowViewType) => T): Record<FarmRowKind, T> =>
  Object.fromEntries(
    Object.values(FarmRowKind).map((kind) => [kind, pick(PLATFORM_FARM_ROWS[kind])]),
  ) as Record<FarmRowKind, T>;

export const QUEUE_REASON_LABELS: Record<QueueReason, () => string> = {
  [QueueReason.ORDERED]: () => t.queue_reason_pinned(),
  [QueueReason.PINNED]: () => t.change_selected(),
  ...byRow((row) => row.label),
};

export const QUEUE_REASON_HINTS: Record<QueueReason, () => string> = {
  [QueueReason.ORDERED]: () => t.badge_hint_reason_ordered(),
  [QueueReason.PINNED]: () => t.pin_rule(),
  ...byRow((row) => row.hint),
};

export const QUEUE_REASON_ICONS: Record<QueueReason, IconName> = {
  [QueueReason.ORDERED]: IconName.GRIP,
  [QueueReason.PINNED]: IconName.PIN,
  ...byRow((row) => row.icon),
};

export const setAsideLabel = (until: string | null | undefined, now: number): string =>
  until ? t.dashboard_queue_blocked_set_aside({ retryTime: strong(relativeTime(until, now)) }) : "";

// ! `SlotsMode::SingleChannel` hysteresis: the « Why? » of whichever side keeps the
// channel first names the minutes left on it.
export const queueMiningHint = (item: QueueItemType): string =>
  item.single_channel_finish_in !== undefined
    ? t.queue_hint_single_channel_finishing({ minutes: strong(item.single_channel_finish_in) })
    : t.badge_hint_queue_mining();

export type QueueBlockViewType = {
  label: (item: QueueItemType, now: number) => string;
  hint: (item: QueueItemType, now: number) => string;
};

// ! What keeps a campaign waiting on every platform; the platform's own reasons come from
// `platform/farm`.
const SHARED_QUEUE_BLOCKS = {
  [QueueBlock.NO_LIVE_CHANNEL]: {
    label: () => t.dashboard_queue_blocked_no_live_channel(),
    hint: () => t.badge_hint_blocked_no_live(),
  },
  [QueueBlock.ONE_CAMPAIGN_AT_A_TIME]: {
    label: () => t.dashboard_queue_blocked_one_campaign_at_a_time(),
    hint: () => t.badge_hint_blocked_one_at_a_time(),
  },
  [QueueBlock.SET_ASIDE]: {
    label: (item, now) => setAsideLabel(item.set_aside_until, now),
    hint: (item) =>
      t.queue_hint_blocked_set_aside({ minutes: strong(item.set_aside_stall_minutes ?? 0) }),
  },
  [QueueBlock.SINGLE_POINTS_PRIORITY]: {
    label: () => t.dashboard_queue_blocked_single_points_priority(),
    hint: (item) => singlePointsPriorityHint(item) || t.badge_hint_blocked_single_points_priority(),
  },
} satisfies Partial<Record<QueueBlock, QueueBlockViewType>>;

export type SharedQueueBlockType = keyof typeof SHARED_QUEUE_BLOCKS;

const QUEUE_BLOCKS: Record<QueueBlock, QueueBlockViewType> = {
  ...SHARED_QUEUE_BLOCKS,
  ...PLATFORM_QUEUE_BLOCKS,
};

export const queueBlockLabel = (item: QueueItemType, now: number): string =>
  item.blocked ? QUEUE_BLOCKS[item.blocked].label(item, now) : "";

export const queueBlockHint = (item: QueueItemType, now: number): string =>
  item.blocked ? QUEUE_BLOCKS[item.blocked].hint(item, now) : "";

// ! A field's hint is never hidden like its text: the default proxy shown there keeps its credentials masked.
export const maskProxyCredentials = (proxy: string): string =>
  proxy.replace(
    /^([a-z][a-z0-9+.-]*:\/\/)?([^/]*)@/i,
    (_match, scheme: string | undefined, credentials: string) =>
      `${scheme ?? ""}${credentials
        .split(":")
        .slice(0, 2)
        .map(() => PROXY_CREDENTIALS_MASK)
        .join(":")}@`,
  );
