import { coreLimits } from "../state/limits";
import { strong } from "../text.utils";

export const maxWatchedChannelsParams = (
  max: number = coreLimits().max_watched_channels,
): {
  maxWatchedChannels: number;
  formattedMaxWatchedChannels: string;
} => {
  return { maxWatchedChannels: max, formattedMaxWatchedChannels: strong(max) };
};
