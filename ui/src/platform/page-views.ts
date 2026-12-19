import type { Component } from "svelte";

import GamificationPanel from "../components/account/GamificationPanel.svelte";
import type { PlacesPlatformType } from "../lib/accounts/places.utils";
import type { AccountSnapshotType } from "../lib/bindings/AccountSnapshotType";
import type { SnapshotType } from "../lib/bindings/SnapshotType";
import type {
  CatalogueKindType,
  PlatformAccountViewType,
  PlatformPageViewType,
} from "../lib/state/page-views";
import { t } from "../lib/i18n/i18n.svelte";
import type { Page } from "../lib/state/state.constants";
import { strong } from "../lib/text.utils";

export const PLATFORM_PAGE_VIEWS: Partial<Record<Page, PlatformPageViewType>> = {};

export const PLATFORM_ACCOUNT_VIEWS: Partial<Record<Page, PlatformAccountViewType>> = {};

// ! The « Drops » page lists Drops campaigns alone: Kick has no badges.
export const PLATFORM_CATALOGUE_KINDS: CatalogueKindType[] = [];

// ! Kick credits a Drop only on a channel watched alone: no channel earns channel points while
// a campaign is farmed, and no campaign takes a place of its own.
export const PLATFORM_PLACES: PlacesPlatformType = {
  beside: null,
  shared: () => false,
  badge: () => false,
  supportLogin: () => null,
  farmOff: () => t.overview_farm_off({ drops: strong(t.farm_master_drops()) }),
  farmHalf: () => null,
  farmNothing: () =>
    t.overview_farm_nothing({
      drops: strong(t.farm_master_drops()),
      points: strong(t.farm_master_points()),
    }),
};

export const PLATFORM_SHEETS: Component[] = [];

// ! The account overview's own panels, after the shared ones.
export const PLATFORM_ACCOUNT_PANELS: Component<{ account: AccountSnapshotType }>[] = [
  GamificationPanel,
];

export const PLATFORM_DIALOGS: Component[] = [];

// ! Kick Miner reads nothing beyond the catalogue once the vault opens.
export const loadPlatformData: (snapshot: SnapshotType) => void = () => {};
