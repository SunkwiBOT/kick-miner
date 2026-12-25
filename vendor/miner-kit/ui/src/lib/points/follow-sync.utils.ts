import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { FollowSyncInterval } from "../bindings/FollowSyncInterval";
import type { FollowSyncOptionsType } from "../bindings/FollowSyncOptionsType";
import type { StreamerSettingsType } from "../bindings/StreamerSettingsType";
import type { SyncedChannelType } from "../bindings/SyncedChannelType";
import { t } from "../i18n/i18n.svelte";

export const FOLLOW_SYNC_INTERVALS: Record<FollowSyncInterval, () => string> = {
  [FollowSyncInterval.MINUTES30]: () => t.updates_interval_minutes({ minutesCount: 30 }),
  [FollowSyncInterval.HOURS1]: () => t.updates_interval_hour(),
  [FollowSyncInterval.HOURS6]: () => t.updates_interval_hours({ hoursCount: 6 }),
  [FollowSyncInterval.HOURS24]: () => t.updates_interval_hours({ hoursCount: 24 }),
};

// ! A channel « Add the channels I follow » put in the list, while it is on.
export const isSynced = (account: AccountSnapshotType, login: string): boolean =>
  account.settings.channel_points.follow_sync.enabled &&
  account.follow_sync.channels.some((channel) => channel.login === login);

// ! The options as a listed channel holds them: the form that edits a channel edits them too.
export const asStreamer = (options: FollowSyncOptionsType): StreamerSettingsType => ({
  ...options,
  login: "",
  enabled: true,
  milestones: [],
  virtual_strategies: [],
});

export const asOptions = (streamer: StreamerSettingsType): FollowSyncOptionsType => {
  const options: Partial<StreamerSettingsType> = { ...streamer };

  delete options.login;
  delete options.enabled;
  delete options.milestones;
  delete options.virtual_strategies;

  return options as FollowSyncOptionsType;
};

const copyMembers = <T extends object>(from: T, to: T, keep: (key: string) => boolean): void => {
  for (const key of new Set([...Object.keys(from), ...Object.keys(to)]) as Set<keyof T & string>) {
    if (keep(key)) {
      continue;
    }

    if (from[key] === undefined) {
      delete to[key];
    } else {
      to[key] = from[key];
    }
  }
};

// ! The synced channels take them at once, as the miner gives them: a page sending the former ones
// back would read as a change made by hand. What was changed by hand stays (`own`).
export const setFollowOptions = (
  settings: AccountSettingsType,
  synced: SyncedChannelType[],
  options: FollowSyncOptionsType,
): void => {
  const own = new Map(synced.map((channel) => [channel.login, new Set(channel.own)]));

  settings.channel_points.follow_sync.options = structuredClone(options);

  for (const streamer of settings.channel_points.streamers) {
    const kept = own.get(streamer.login);

    if (!kept) {
      continue;
    }

    const { predictions, ...others } = structuredClone(options);

    Object.assign(
      streamer,
      Object.fromEntries(Object.entries(others).filter(([key]) => !kept.has(key))),
    );
    copyMembers(predictions, streamer.predictions, (key) => kept.has(`predictions.${key}`));
  }
};

// ! A channel list taken from another account or a file: what this account's own follow sync did
// is told apart from it (`FollowSyncSettings.revision`).
export const fromElsewhere = (settings: AccountSettingsType): void => {
  settings.channel_points.follow_sync.revision = 0;
};
