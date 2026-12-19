import type { SearchChannelType } from "../lib/bindings/SearchChannelType";

// ! Kick's search tells no verified channel apart.
export const channelVerified: (channel: SearchChannelType) => boolean = () => false;

export const PLATFORM_CHANNEL_DEFAULTS = {};
