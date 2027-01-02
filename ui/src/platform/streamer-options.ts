import type { OptionAccessType } from "../lib/accounts/options.types";

// ! A channel's own options on Kick: its on/off switch alone.
export enum StreamerOption {
  ENABLED = "ENABLED",
}

export const STREAMER_OPTION_ACCESS: Record<StreamerOption, OptionAccessType> = {
  [StreamerOption.ENABLED]: {
    read: (streamer) => streamer.enabled,
    copy: (from, to) => {
      to.enabled = from.enabled;
    },
  },
};
