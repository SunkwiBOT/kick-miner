import type { OptionAccessType } from "../lib/accounts/predictions.utils";

// ! A channel's own options on Kick, before the bet ones (`StreamerOption`): its on/off switch alone.
export enum PlatformStreamerOption {
  ENABLED = "ENABLED",
}

export const PLATFORM_STREAMER_OPTIONS: Record<PlatformStreamerOption, OptionAccessType> = {
  [PlatformStreamerOption.ENABLED]: {
    read: (streamer) => streamer.enabled,
    copy: (from, to) => {
      to.enabled = from.enabled;
    },
  },
};
