import type { Component } from "svelte";

import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { IconName } from "../icons.constants";
import type { AccountDropsTab } from "../state/routes.constants";

// ! A tab of the app's own on an account's Drops page, right after the shared tab `after`;
// `value` is its slug.
export type DropsPlatformTabType = {
  value: string;
  after: AccountDropsTab;
  label: () => string;
  // ! None when its label's brand logo is its picture (« Steam »).
  icon?: IconName;
  count: (account: AccountSnapshotType) => number | undefined;
  component: Component<{ account: AccountSnapshotType }>;
  // ! The tab serves the campaigns' farm alone: an account with every campaign switch off shows
  // `FeatureOff` there instead.
  dropsOnly: boolean;
};

// ! The app's own column of the farm order tab, between the queue and the list ordering it;
// `shown` says whether it holds anything for this account, so an empty one takes no column.
export type OrderColumnType = {
  component: Component<{ account: AccountSnapshotType }>;
  shown: (account: AccountSnapshotType) => boolean;
};
