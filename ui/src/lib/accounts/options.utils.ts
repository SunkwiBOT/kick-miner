import type { StreamerSettingsType } from "../bindings/StreamerSettingsType";
import { StreamerOption } from "./accounts.constants";
import {
  PREDICTION_OPTION_PARTS,
  PREDICTION_OPTIONS,
  type OptionAccessType,
} from "./predictions.utils";

const OPTIONS: Record<StreamerOption, OptionAccessType> = {
  [StreamerOption.ENABLED]: {
    read: (streamer) => streamer.enabled,
    copy: (from, to) => {
      to.enabled = from.enabled;
    },
  },
  ...PREDICTION_OPTIONS,
};

const PARTS: Partial<Record<StreamerOption, StreamerOption[]>> = PREDICTION_OPTION_PARTS;

export const STREAMER_OPTIONS = Object.values(StreamerOption);

export const withParts = (option: StreamerOption): StreamerOption[] => [
  option,
  ...(PARTS[option] ?? []),
];

export const mixedOptions = (streamers: StreamerSettingsType[]): StreamerOption[] =>
  STREAMER_OPTIONS.filter((option) => {
    const values = new Set(streamers.map((streamer) => OPTIONS[option].read(streamer)));

    return values.size > 1;
  });

export const differingOptions = (
  a: StreamerSettingsType,
  b: StreamerSettingsType,
  among: StreamerOption[],
): StreamerOption[] =>
  among.filter((option) => OPTIONS[option].read(a) !== OPTIONS[option].read(b));

// ! In the enum's order, whatever the order given: a condition before its parts.
export const copyOptions = (
  from: StreamerSettingsType,
  to: StreamerSettingsType,
  options: StreamerOption[],
): void => {
  for (const option of STREAMER_OPTIONS.filter((item) => options.includes(item))) {
    OPTIONS[option].copy(from, to);
  }
};
