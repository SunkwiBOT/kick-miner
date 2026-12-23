// ! « Add the channels I follow » in the demo: every account follows the same invented channels, a
// read takes a moment, then puts them in the list and gives them the options chosen for them.
import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { FollowSyncViewType } from "../bindings/FollowSyncViewType";
import { asStreamer } from "../points/follow-sync.utils";
import { demoAvatar } from "./demo-avatar";

const READ_MS = 1_800;

const FOLLOWED = [
  { login: "quartzelune", displayName: "QuartzeLune" },
  { login: "savanefrite", displayName: "SavaneFrite" },
  { login: "marmotteturbo", displayName: "MarmotteTurbo" },
];

export const DEMO_FOLLOWED_CHANNELS = FOLLOWED.map(({ login, displayName }) => ({
  id: `demo-followed-${login}`,
  login,
  display_name: displayName,
  avatar_url: demoAvatar(login),
  live: false,
}));

type FollowSyncAccountType = { id: string; settings: AccountSettingsType };

const views = new Map<string, FollowSyncViewType>();
const removedByHand = new Map<string, Set<string>>();

export const demoFollowSync = (accountId: string): FollowSyncViewType =>
  views.get(accountId) ?? { running: false, channels: [] };

const finish = (account: FollowSyncAccountType, supportLogin: string | null): void => {
  const points = account.settings.channel_points;
  const before = demoFollowSync(account.id);
  const listed = new Set(points.streamers.map((streamer) => streamer.login));
  const removed = removedByHand.get(account.id);
  const added = FOLLOWED.map((channel) => channel.login).filter(
    (login) => !listed.has(login) && !removed?.has(login),
  );
  const arrivals = added.map((login) => ({
    ...asStreamer(structuredClone(points.follow_sync.options)),
    login,
  }));
  // ! As the core does: the app's support channel stays last where it was.
  const last = points.streamers.at(-1)?.login === supportLogin ? -1 : undefined;

  account.settings = {
    ...account.settings,
    channel_points: {
      ...points,
      streamers: [
        ...points.streamers.slice(0, last),
        ...arrivals,
        ...(last === undefined ? [] : points.streamers.slice(last)),
      ],
      follow_sync: {
        ...points.follow_sync,
        revision: points.follow_sync.revision + Number(added.length > 0),
      },
    },
  };
  views.set(account.id, {
    running: false,
    last: { at: new Date().toISOString(), failed: false, added, removed: [] },
    channels: [...before.channels, ...added.map((login) => ({ login, own: [] }))],
  });
};

export const readDemoFollows = (
  account: FollowSyncAccountType,
  supportLogin: string | null,
  push: () => void,
): void => {
  const before = demoFollowSync(account.id);

  if (before.running) {
    return;
  }

  views.set(account.id, { ...before, running: true });
  setTimeout(() => {
    finish(account, supportLogin);
    push();
  }, READ_MS);
};

// ! What a save changes: a first read once it is turned on, and a channel taken out by hand stays out.
export const savedDemoFollows = (
  account: FollowSyncAccountType,
  before: AccountSettingsType,
  supportLogin: string | null,
  push: () => void,
): void => {
  const listed = new Set(
    account.settings.channel_points.streamers.map((streamer) => streamer.login),
  );
  const view = demoFollowSync(account.id);
  const gone = view.channels.filter((channel) => !listed.has(channel.login));

  if (gone.length > 0) {
    removedByHand.set(
      account.id,
      new Set([...(removedByHand.get(account.id) ?? []), ...gone.map((channel) => channel.login)]),
    );
    views.set(account.id, {
      ...view,
      channels: view.channels.filter((channel) => listed.has(channel.login)),
    });
  }

  if (
    account.settings.channel_points.follow_sync.enabled &&
    !before.channel_points.follow_sync.enabled
  ) {
    readDemoFollows(account, supportLogin, push);
  }
};
