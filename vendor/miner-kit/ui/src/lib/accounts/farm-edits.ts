import { FarmRowChoice } from "./farm.utils";
import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { FarmRowKind } from "../bindings/FarmRowKind";
import type { FarmRowType } from "../bindings/FarmRowType";
import type { FarmSort } from "../bindings/FarmSort";
import type { SlotPurposeKind } from "../bindings/SlotPurposeKind";
import {
  changeAccounts,
  rowMoved,
  settingSwitched,
  settingValue,
  singlePriorityMoved,
  type ChangeToastType,
} from "../state/bulk.svelte";
import { t } from "../i18n/i18n.svelte";
import { moveLike, placeOf } from "./changes.utils";
import type { FarmSwitchType } from "./farm-switches";
import { PLATFORM_FARM_ROWS } from "../../platform/farm";
import { singlePriorityRow, type SlotsModeViewType } from "./slots-mode.utils";

// ! The farm list, its switches and menus save at once, with their toast and « Apply to other
// accounts »: each change replays on another account as itself, never as a copy of the list.
const save = (
  account: AccountSnapshotType,
  said: ChangeToastType,
  apply: (settings: AccountSettingsType) => void,
): Promise<void> => changeAccounts([account.id], said, apply);

const editRow = (
  settings: AccountSettingsType,
  kind: FarmRowKind,
  edit: (row: FarmRowType) => FarmRowType,
): void => {
  settings.farm.rows = settings.farm.rows.map((row) => (row.kind === kind ? edit(row) : row));
};

export const moveFarmRow = (
  account: AccountSnapshotType,
  rows: FarmRowType[],
  moved: FarmRowType,
): Promise<void> => {
  const kinds = rows.map((row) => row.kind);
  const place = placeOf(kinds, moved.kind);

  return save(
    account,
    rowMoved(PLATFORM_FARM_ROWS[moved.kind].label(), place.index),
    (settings) => {
      const order = moveLike(
        settings.farm.rows.map((row) => row.kind),
        moved.kind,
        place,
      );

      if (order) {
        settings.farm.rows = order.flatMap((kind) =>
          settings.farm.rows.filter((row) => row.kind === kind),
        );
      }
    },
  );
};

export const setFarmRowOn = (
  account: AccountSnapshotType,
  kind: FarmRowKind,
  enabled: boolean,
): Promise<void> =>
  save(account, settingSwitched(PLATFORM_FARM_ROWS[kind].label(), enabled), (settings) =>
    editRow(settings, kind, (row) => ({ ...row, enabled })),
  );

export const setFarmRowChoice = (
  account: AccountSnapshotType,
  kind: FarmRowKind,
  chosen: FarmRowChoice,
  choice: string,
): Promise<void> =>
  save(account, settingValue(PLATFORM_FARM_ROWS[kind].label(), choice), (settings) =>
    editRow(settings, kind, (row) => ({
      ...row,
      pinned_only: chosen === FarmRowChoice.PINNED,
      priority_only: chosen === FarmRowChoice.PRIORITY || undefined,
    })),
  );

export const setFarmSort = (
  account: AccountSnapshotType,
  sort: FarmSort,
  setting: string,
  choice: string,
): Promise<void> =>
  save(account, settingValue(setting, choice), (settings) => (settings.farm.sort = sort));

// ! Every master switch, the campaign sides' and channel points', saves at once like the rest.
export const setFarmSwitch = (
  account: AccountSnapshotType,
  farmSwitch: FarmSwitchType,
  on: boolean,
): Promise<void> =>
  save(account, settingSwitched(farmSwitch.label(), on), (settings) =>
    farmSwitch.set(settings, on),
  );

// ! What a notice says is off, turned on from it: only where one switch alone keeps it off, several
// leave the choice to the user.
export const turnOnAlone = (
  account: AccountSnapshotType,
  switches: readonly FarmSwitchType[],
): (() => void) | undefined =>
  switches.length === 1 ? () => void setFarmSwitch(account, switches[0], true) : undefined;

// ! A watch-slot card saves at once, like the single-channel priority list under it: the cards
// and that list are one setting, never half of it waiting for the save bar.
export const setSlotsMode = (
  account: AccountSnapshotType,
  view: SlotsModeViewType,
): Promise<void> =>
  save(
    account,
    settingValue(t.account_slots_title(), view.title()),
    (settings) => (settings.slots_mode = view.value),
  );

// ! `SlotsMode.SINGLE_CHANNEL`'s priority list moved: saved like the other draggable lists.
export const moveSinglePriority = (
  account: AccountSnapshotType,
  order: SlotPurposeKind[],
  moved: SlotPurposeKind,
): Promise<void> => {
  const place = placeOf(order, moved);

  return save(
    account,
    singlePriorityMoved(singlePriorityRow(moved).title(), place.index),
    (settings) => {
      const next = moveLike(settings.single_priority, moved, place);

      if (next) {
        settings.single_priority = next as SlotPurposeKind[];
      }
    },
  );
};

// ! A switch of a draggable list's own rule (the viewing order's), saved like the list itself.
export const saveSwitch = (
  account: AccountSnapshotType,
  setting: string,
  on: boolean,
  apply: (settings: AccountSettingsType) => void,
): Promise<void> => save(account, settingSwitched(setting, on), apply);

export const saveValue = (
  account: AccountSnapshotType,
  setting: string,
  choice: string,
  apply: (settings: AccountSettingsType) => void,
): Promise<void> => save(account, settingValue(setting, choice), apply);
