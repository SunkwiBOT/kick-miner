import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { StreamerSettingsType } from "../bindings/StreamerSettingsType";
import type { StreamerViewType } from "../bindings/StreamerViewType";

// ! What a platform's own badge or block of a streamer row (`PLATFORM_STREAMER_BADGES`,
// `PLATFORM_STREAMER_FOOTERS`) is drawn from: `login` always names the row even before any
// telemetry arrives, so a block tied to one exact channel (DropsAlerts' own) still knows which
// row it is and can show its empty state instead of hiding outright.
export type StreamerBadgePropsType = {
  account: AccountSnapshotType;
  login: string;
  view: StreamerViewType | undefined;
};

// ! What a platform's own note in the channel list's header (`PLATFORM_STREAMER_LIST_NOTES`) is
// drawn from: a limit the platform counts over the whole list.
export type StreamerListNotePropsType = { account: AccountSnapshotType };

// ! The app's support channel in every streamer list: never removed, only switched off; last of
// the list, a line above it says it is out of the list.
export type ReservedStreamerType = {
  login: string;
  hint: string;
  keep: string;
};

// ! A switch of the app's own in the setup wizard's streamers step: `fresh` is its value for
// accounts just added, the others keep theirs (`current`); `apply` writes it into the list of each
// account it is `offered` to.
export type SetupStreamersSwitchType = {
  title: () => string;
  hint: () => string;
  offered: (account: AccountSnapshotType) => boolean;
  fresh: boolean;
  current: (streamers: StreamerSettingsType[]) => boolean;
  hides: (login: string) => boolean;
  apply: (streamers: StreamerSettingsType[], on: boolean) => StreamerSettingsType[];
};
