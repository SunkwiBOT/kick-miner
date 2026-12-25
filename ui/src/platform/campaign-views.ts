import type { TimedDropType } from "../lib/bindings/TimedDropType";
import type {
  CampaignState,
  PlatformCampaignFacet,
  PlatformCampaignState,
} from "../lib/accounts/campaign-groups.constants";
import type { AccountCampaignType } from "../lib/accounts/campaign-groups.utils";
import type { CampaignStateViewType, StateViewType } from "../lib/accounts/campaign-states.utils";
import type { OpenStateSettingType } from "../lib/accounts/left-out.utils";
import type { QueueItemType } from "../lib/bindings/QueueItemType";

// ! Kick Miner's campaigns take only the shared states and facets: a finished one waits for
// nothing beyond the watch.
export type PlatformFacetValueType = { facet: never; value: never };

// ! No state follows a setting Kick Miner alone has.
export const PLATFORM_STATE_SETTINGS: Partial<Record<CampaignState, OpenStateSettingType>> = {};

export const PLATFORM_STATE_VIEWS: Record<PlatformCampaignState, StateViewType> = {};

export const unwatchedState: (drops: readonly TimedDropType[]) => CampaignState | null = () => null;

export const PLATFORM_FACET_VALUES: readonly PlatformFacetValueType[] = [];

export const platformFacets: (entry: AccountCampaignType) => PlatformFacetValueType[] = () => [];

export const PLATFORM_FACET_TITLES: Record<PlatformCampaignFacet, () => string> = {};

export const platformFacetLabel = (option: PlatformFacetValueType): never => option.value;

// ! Kick has no badges: no campaign gives both sides.
export const farmedForView: (item: QueueItemType) => CampaignStateViewType | null = () => null;

export const dropsKeptOutUnlinked: (item: QueueItemType) => boolean = () => false;
