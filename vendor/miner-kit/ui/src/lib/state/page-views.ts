import type { Component } from "svelte";

import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { CampaignType } from "../bindings/CampaignType";
import type { SnapshotType } from "../bindings/SnapshotType";
import type { TimelineView } from "../catalogue/timeline.constants";
import type { IconName } from "../icons.constants";
import type { Page } from "./state.constants";
import type { BadgeMeaning } from "../badge-meanings.constants";

// ! A kind of reward of the platform's own the global Drops page shows besides the Drops
// campaigns, picked by the `kind` filter beside the view's; `value` is its slug. `apart`: never
// counted with the others in the menu.
export type CatalogueKindType = {
  value: string;
  label: () => string;
  icon: IconName;
  meaning?: BadgeMeaning;
  count: () => number;
  apart?: boolean;
  component: Component<{ snapshot: SnapshotType; view: TimelineView }>;
};

// ! A kind of campaign of the platform's own an account's campaigns tab sorts apart from the
// Drops ones, by the same `kind` filter; a campaign no kind matches is a Drops one. With its `own`
// list, counted its own way, that kind shows there alone: neither in the inventory nor among the
// claimed ones.
export type CampaignKindType = {
  value: string;
  label: () => string;
  icon: IconName;
  matches: (campaign: CampaignType) => boolean;
  own?: {
    component: Component<{ account: AccountSnapshotType }>;
    count: (account: AccountSnapshotType) => number;
  };
};

export const shownApart = (campaign: CampaignType, kinds: readonly CampaignKindType[]): boolean =>
  kinds.some((kind) => kind.own !== undefined && kind.matches(campaign));

// ! The platform's own extra destination for a finished campaign (its own badge collection),
// shown beside the Inventory on the Campagnes tab's line for a finished campaign; `null` where
// the Inventory alone already says where it went.
export type FinishedCampaignLinkType = {
  value: string;
  label: () => string;
  icon: IconName;
};

// ! A page of the platform's own, shown in the menu right after `after`.
export type PlatformPageViewType = {
  component: Component<{ snapshot: SnapshotType }>;
  title: () => string;
  label: () => string;
  count?: () => number;
  after: Page;
};

// ! A panel of the platform's own in an account's overview; `unread` says why nothing is known of
// the account yet.
export type AccountPanelPropsType = { account: AccountSnapshotType; unread: string | null };

export type PlatformAccountViewType = {
  component: Component<{ account: AccountSnapshotType; snapshot: SnapshotType }>;
  label: () => string;
  after: Page;
};

export type TourStepType = {
  page: Page;
  needsAccount: boolean;
  title: () => string;
  text: () => string;
};

export type NavItemType = { page: Page; label: string; count?: number };

// ! The shared menu with the platform's own entries placed after theirs.
export const withPlatformItems = <
  T extends { label: () => string; count?: () => number; after: Page },
>(
  items: NavItemType[],
  views: Partial<Record<Page, T>>,
): NavItemType[] =>
  items.flatMap((item) => [
    item,
    ...Object.entries(views)
      .filter(([, view]) => view.after === item.page)
      .map(([page, view]) => ({
        page: page as Page,
        label: view.label(),
        count: view.count?.(),
      })),
  ]);
