import type {
  FarmMasterViewType,
  FarmRowViewType,
  PinnedChoiceType,
} from "../lib/accounts/farm.utils";
import { pinnedOnlyHint } from "../lib/accounts/farm.utils";
import type { QueueBlockViewType, SharedQueueBlockType } from "../lib/accounts/accounts.utils";
import type { AccountSnapshotType } from "../lib/bindings/AccountSnapshotType";
import type { QueueBlock } from "../lib/bindings/QueueBlock";
import type { QueueItemType } from "../lib/bindings/QueueItemType";
import type { CategoryEntryType } from "../lib/bindings/CategoryEntryType";
import type { AccountSettingsType } from "../lib/bindings/AccountSettingsType";
import { FarmRowKind } from "../lib/bindings/FarmRowKind";
import { MinerKind } from "../lib/bindings/MinerKind";
import { SlotsMode } from "../lib/bindings/SlotsMode";
import { t } from "../lib/i18n/i18n.svelte";
import { number } from "../lib/format.utils";
import { IconName } from "../lib/icons.constants";
import { navigateTab } from "../lib/state/router";
import { AccountDropsTab, ACCOUNT_DROPS_TAB_PARAM } from "../lib/state/routes.constants";
import { Page } from "../lib/state/state.constants";
import { showSpotlight } from "../lib/spotlight.svelte";
import { linkMarker, strong } from "../lib/text.utils";
import { maxWatchedChannelsParams } from "../lib/accounts/slots.utils";

// ! No Steam library to check a priority category against.
export const PLATFORM_STEAM_OWNED = (_account: AccountSnapshotType): CategoryEntryType[] => [];

const PINNED_CAMPAIGNS: PinnedChoiceType = {
  all: () => t.farm_pinned_all_campaigns(),
  only: () => t.farm_pinned_only_campaigns(),
  onlyHint: () => t.farm_pinned_only_campaigns_hint(),
};

const PINNED_LINKED: PinnedChoiceType = {
  ...PINNED_CAMPAIGNS,
  onlyHint: (farm) => pinnedOnlyHint(farm, PLATFORM_FARM_ROWS),
};

// ! « Copy from another account », Drops side: what it farms and its exclusions.
export const copyFarmSettings = (
  settings: AccountSettingsType,
  copied: AccountSettingsType,
): void => {
  settings.farm = structuredClone(copied.farm);
  settings.drops = structuredClone(copied.drops);
  settings.exclusions = structuredClone(copied.exclusions);
};

export const PLATFORM_FARM_MASTERS: readonly FarmMasterViewType[] = [
  {
    key: "drops",
    miner: MinerKind.DROPS,
    label: () => t.farm_master_drops(),
    hint: () => t.farm_master_drops_hint(),
  },
];

// ! Kick has no Steam library and no subscriber-only Drops: its rows are the priority categories,
// the in-game items and emotes, the linked and unlinked categories, then the badges.
export const PLATFORM_FARM_ROWS: Record<FarmRowKind, FarmRowViewType> = {
  [FarmRowKind.PRIORITY_CATEGORIES]: {
    icon: IconName.STAR,
    label: () => t.farm_row_priority_categories(),
    hint: () => t.farm_row_priority_categories_hint(),
    detail: (account) =>
      t.farm_priority_count({
        count: strong(number(account.settings.farm.priority_categories.length)),
      }),
    beta: false,
    pinned: null,
    setAsideByPins: true,
    master: "drops",
    goto: {
      label: () => t.drops_tab_priorities_exclusions(),
      open: (account) => {
        navigateTab(
          Page.ACCOUNT_DROPS,
          ACCOUNT_DROPS_TAB_PARAM,
          AccountDropsTab.PRIORITIES_EXCLUSIONS,
          account.id,
        );
        void showSpotlight(["[data-priority-categories]"]);
      },
    },
  },
  [FarmRowKind.IN_GAME_ITEMS]: {
    icon: IconName.PACKAGE,
    label: () => t.farm_row_in_game_items(),
    hint: () => t.farm_row_in_game_items_hint(),
    beta: false,
    pinned: null,
    setAsideByPins: false,
    master: "drops",
  },
  [FarmRowKind.EMOTES]: {
    icon: IconName.SMILE_PLUS,
    label: () => t.farm_row_emotes(),
    hint: () => t.farm_row_emotes_hint(),
    beta: false,
    pinned: null,
    setAsideByPins: false,
    master: "drops",
  },
  [FarmRowKind.LINKED]: {
    icon: IconName.LINK,
    label: () => t.farm_row_linked(),
    hint: () => t.farm_row_linked_hint(),
    beta: false,
    pinned: PINNED_LINKED,
    setAsideByPins: false,
    master: "drops",
  },
  [FarmRowKind.UNLINKED]: {
    icon: IconName.GIFT,
    label: () => t.farm_row_unlinked(),
    hint: () => t.farm_row_unlinked_hint(),
    beta: false,
    pinned: {
      ...PINNED_CAMPAIGNS,
      priority: {
        label: () => t.farm_unlinked_priority_only(),
        hint: () =>
          t.farm_unlinked_priority_only_hint({ row: strong(t.farm_row_priority_categories()) }),
      },
    },
    setAsideByPins: false,
    master: "drops",
  },
  [FarmRowKind.BADGES]: {
    icon: IconName.AWARD,
    label: () => t.farm_row_badges(),
    hint: () => t.farm_row_badges_hint(),
    beta: false,
    pinned: null,
    setAsideByPins: false,
    master: "drops",
  },
};

// ! Kick has no `TWO_POINTS_CHANNELS`: its single live session never credits three channels.
export const PLATFORM_SLOTS_MODES = [
  {
    value: SlotsMode.ONE_POINTS_CHANNEL,
    title: () => t.slots_mode_one_point_title(),
    description: () => t.slots_mode_one_point_hint(maxWatchedChannelsParams()),
    summary: () => t.slots_summary_one_point(maxWatchedChannelsParams()),
  },
  {
    value: SlotsMode.SINGLE_CHANNEL,
    title: () => t.slots_mode_single_title(),
    description: () => t.slots_mode_single_hint(),
    summary: () => t.slots_summary_single(),
  },
];

// ! Every master switch off: the hint names each one.
export const farmNothingHint = (): string =>
  t.overview_farm_nothing({
    drops: linkMarker(0),
    points: linkMarker(1),
  });

// ! Every reason a campaign waits on Kick is a shared one.
export const PLATFORM_QUEUE_BLOCKS: Record<
  Exclude<QueueBlock, SharedQueueBlockType>,
  QueueBlockViewType
> = {};

// ! Kick has no streak bonus to hold a channel for.
export const singlePointsPriorityHint = (_item: QueueItemType): string => "";
