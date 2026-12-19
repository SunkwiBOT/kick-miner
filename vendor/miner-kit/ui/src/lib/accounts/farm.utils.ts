import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { FarmMastersType } from "../bindings/FarmMastersType";
import type { FarmRowType } from "../bindings/FarmRowType";
import type { MinerKind } from "../bindings/MinerKind";
import type { IconName } from "../icons.constants";

export type FarmMasterKey = keyof FarmMastersType;

// ! A pinnable row's choice (`FarmRowKind::pinnable`): every campaign it takes, or only the pinned.
export type PinnedChoiceType = { all: () => string; only: () => string; onlyHint: () => string };

export type FarmRowViewType = {
  icon: IconName;
  label: () => string;
  hint: () => string;
  beta: boolean;
  pinned: PinnedChoiceType | null;
  // ! The master switch(es) that stop every campaign this row takes: one key for a row tied to a
  // single side (Drops or Badges), several for a row open to either side (stopped only once every
  // one of them is off: `category_entry_matches` and `priority_index` take any campaign kind).
  master: FarmMasterKey | readonly FarmMasterKey[] | null;
  // ! Why the row takes nothing for this account whatever its switch (no Steam account given).
  unavailable?: (account: AccountSnapshotType) => string | null;
  // ! A line under its description that counts what the row holds for this account.
  detail?: (account: AccountSnapshotType) => string;
  // ! A row whose own editor is on another tab: a button that takes the user there, spotlighted
  // on arrival.
  goto?: { label: () => string; open: (account: AccountSnapshotType) => void };
};

// ! `miner`: what the account's header and Home name this side by while it farms it.
export type FarmMasterViewType = {
  key: FarmMasterKey;
  miner: MinerKind;
  label: () => string;
  hint: () => string;
};

export const sameFarmRows = (a: FarmRowType[], b: FarmRowType[]): boolean =>
  a.length === b.length &&
  a.every(
    (row, index) =>
      row.kind === b[index].kind &&
      row.enabled === b[index].enabled &&
      row.pinned_only === b[index].pinned_only,
  );

// ! A row is paused when every master it depends on is off: a single-side row by its one master,
// a row open to either side only once both are off.
export const farmRowPaused = (view: FarmRowViewType, masters: FarmMastersType): boolean => {
  if (view.master === null) {
    return false;
  }

  const keys: readonly FarmMasterKey[] = Array.isArray(view.master) ? view.master : [view.master];

  return keys.every((key) => !masters[key]);
};
