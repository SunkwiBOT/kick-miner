import type { IconName } from "../icons.constants";
import type { ChannelType } from "../bindings/ChannelType";
import type { StreamerSettingsType } from "../bindings/StreamerSettingsType";
import { app } from "../state/app.svelte";

export type ImportActionType = {
  label: string;
  // ! The longest its count can make the label.
  widest?: string[];
  icon: IconName;
  busy: boolean;
  busyLabel: string;
  disabled: boolean;
  run: () => void;
};

export type ImportCandidateType = {
  login: string;
  channel: ChannelType | undefined;
};

// ! A channel the user adds starts from the core's own options (`new_streamer`): every screen
// that adds one renders only once the snapshot exists.
export const newStreamer = (login: string): StreamerSettingsType => {
  if (!app.snapshot) {
    throw new Error("A channel added before app.snapshot exists");
  }

  return { ...$state.snapshot(app.snapshot.new_streamer), login, enabled: true };
};

export const fromChannels = (channels: ChannelType[]): ImportCandidateType[] =>
  channels.map((channel) => ({ login: channel.login, channel }));
