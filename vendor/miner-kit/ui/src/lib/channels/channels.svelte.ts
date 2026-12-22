import { streamerView } from "../accounts/streamer-view.utils";
import { lookupChannels } from "../api/client";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { ChannelType } from "../bindings/ChannelType";
import type { SearchChannelType } from "../bindings/SearchChannelType";
import type { SnapshotType } from "../bindings/SnapshotType";
import { app } from "../state/app.svelte";
import { coreLimits } from "../state/limits";
import { OWN_CHANNELS } from "../../platform/platform.constants";
import { PLATFORM_CHANNEL_DEFAULTS } from "../../platform/search";

// ! Our own channels are known from the start, with their brand picture: a row never draws their
// initial while the platform's own answer is on its way, or if it never comes.
export const knownChannels: Partial<Record<string, ChannelType>> = $state(
  Object.fromEntries(
    OWN_CHANNELS.map((channel) => [
      channel.login,
      {
        id: "",
        login: channel.login,
        display_name: channel.name,
        avatar_url: channel.picture,
        live: false,
        ...PLATFORM_CHANNEL_DEFAULTS,
      },
    ]),
  ),
);

const asked = new Set<string>();
let queued: string[] = [];
let flushing = false;

export const rememberChannels = (channels: ChannelType[]): void => {
  for (const channel of channels) {
    knownChannels[channel.login] = {
      ...channel,
      avatar_url: channel.avatar_url ?? knownChannels[channel.login]?.avatar_url,
    };
  }
};

export const accountChannel = (
  account: AccountSnapshotType,
  login: string,
): ChannelType | undefined => streamerView(account, login)?.channel ?? knownChannels[login];

export const searchedChannel = (found: SearchChannelType): ChannelType => ({
  id: found.id,
  login: found.login,
  display_name: found.display_name,
  avatar_url: found.avatar_url,
  live: found.live,
  ...PLATFORM_CHANNEL_DEFAULTS,
});

const flush = async (): Promise<void> => {
  flushing = true;

  try {
    while (queued.length > 0) {
      const batch = queued.splice(0, coreLimits().channels_lookup_max);

      try {
        rememberChannels((await lookupChannels(batch)).channels);
      } catch (e: unknown) {
        // ! Pictures are a nicety: the names show anyway.
        for (const login of batch) {
          asked.delete(login);
        }
      }
    }
  } finally {
    flushing = false;
  }
};

// ! A session that ends drops what it still had to look up: the next one asks again.
export const forgetChannelLookups = (): void => {
  for (const login of queued) {
    asked.delete(login);
  }

  queued = [];
};

// ! A channel known only from a search (no id) is read in full: its category and viewers.
export const ensureChannels = (logins: string[]): void => {
  const wanted = logins.filter((login) => !knownChannels[login]?.id && !asked.has(login));

  if (wanted.length === 0) {
    return;
  }

  for (const login of wanted) {
    asked.add(login);
  }

  queued.push(...wanted);

  if (!flushing) {
    queueMicrotask(() => void flush());
  }
};

const liveIndexes = new WeakMap<SnapshotType, Map<string, boolean>>();

const liveIndexOf = (snapshot: SnapshotType): Map<string, boolean> => {
  const known = liveIndexes.get(snapshot);

  if (known) {
    return known;
  }

  const index = new Map<string, boolean>();

  for (const account of snapshot.accounts) {
    for (const channel of [
      ...account.slots.map((slot) => slot.channel),
      ...account.streamers.map((view) => view.channel),
    ]) {
      if (channel && (channel.live || !index.has(channel.login))) {
        index.set(channel.login, channel.live);
      }
    }
  }

  liveIndexes.set(snapshot, index);

  return index;
};

export const isLive = (login: string | null | undefined): boolean => {
  if (!login) {
    return false;
  }

  const reported = app.snapshot ? liveIndexOf(app.snapshot).get(login) : undefined;

  return reported ?? knownChannels[login]?.live === true;
};
