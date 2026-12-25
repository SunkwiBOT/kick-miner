import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { CampaignType } from "../bindings/CampaignType";
import type { FarmMastersType } from "../bindings/FarmMastersType";
import { FarmRowKind } from "../bindings/FarmRowKind";
import type { FarmRowType } from "../bindings/FarmRowType";
import type { FarmSettingsType } from "../bindings/FarmSettingsType";
import type { MinerKind } from "../bindings/MinerKind";
import { listAll, orderSentence } from "../format.utils";
import { t } from "../i18n/i18n.svelte";
import type { IconName } from "../icons.constants";
import { strong, type TextLinkType } from "../text.utils";

export type FarmMasterKey = keyof FarmMastersType;

// ! A pinnable row's choice (`FarmRowKind::pinnable`): every campaign it takes, or only the pinned.
export type PinnedChoiceType = {
  all: () => string;
  only: () => string;
  onlyHint: (farm: FarmSettingsType) => string;
  // ! The unlinked row's third choice: the campaigns of the priority categories alone.
  priority?: { label: () => string; hint: () => string };
};

export type FarmRowViewType = {
  icon: IconName;
  label: () => string;
  hint: () => string;
  // ! What its hint names (`linkMarker`), for this account.
  links?: (accountId: string) => TextLinkType[];
  beta: boolean;
  pinned: PinnedChoiceType | null;
  // ! It takes campaigns the user did not pin: « Only my pinned campaigns », once chosen, switches it
  // off (`FarmRowKind::set_aside_by_pins`).
  setAsideByPins: boolean;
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

// ! `miner`: what the account's header and Home name this side by while it farms it. `takes`: the
// campaigns this switch can keep from being farmed, any of them when unset.
export type FarmMasterViewType = {
  key: FarmMasterKey;
  miner: MinerKind;
  label: () => string;
  hint: () => string;
  links?: (accountId: string) => TextLinkType[];
  takes?: (campaign: CampaignType) => boolean;
};

export enum FarmRowChoice {
  ALL = "ALL",
  PINNED = "PINNED",
  PRIORITY = "PRIORITY",
}

export const farmRowChoice = (row: FarmRowType): FarmRowChoice => {
  if (row.pinned_only) {
    return FarmRowChoice.PINNED;
  }

  return row.priority_only ? FarmRowChoice.PRIORITY : FarmRowChoice.ALL;
};

export const farmChoiceLabel = (choice: PinnedChoiceType, value: FarmRowChoice): string => {
  if (value === FarmRowChoice.PRIORITY) {
    return choice.priority?.label() ?? "";
  }

  return value === FarmRowChoice.PINNED ? choice.only() : choice.all();
};

// ! The core's own rule (`FarmRow::lets_priority_pass`, `FarmRow::takes`): with « Only my priority
// categories », the unlinked row is on and takes no campaign of its own.
export const letsPriorityPass = (row: FarmRowType): boolean =>
  row.enabled && farmRowChoice(row) === FarmRowChoice.PRIORITY;

export const farmRowTakes = (row: FarmRowType): boolean => row.enabled && !letsPriorityPass(row);

export const sameFarmRows = (a: FarmRowType[], b: FarmRowType[]): boolean =>
  a.length === b.length &&
  a.every(
    (row, index) =>
      row.kind === b[index].kind &&
      row.enabled === b[index].enabled &&
      row.pinned_only === b[index].pinned_only &&
      Boolean(row.priority_only) === Boolean(b[index].priority_only),
  );

const rowMasters = ({ master }: FarmRowViewType): readonly FarmMasterKey[] =>
  master === null ? [] : typeof master === "string" ? [master] : master;

// ! A row is paused when every master it depends on is off: a single-side row by its one master,
// a row open to either side only once both are off.
export const farmRowPaused = (view: FarmRowViewType, masters: FarmMastersType): boolean => {
  const keys = rowMasters(view);

  return keys.length > 0 && keys.every((key) => !masters[key]);
};

// ! The switches above the list a row depends on: every one of them is off while it is paused.
export const rowSwitches = (
  view: FarmRowViewType,
  masters: readonly FarmMasterViewType[],
): FarmMasterViewType[] => {
  const keys = rowMasters(view);

  return masters.filter(({ key }) => keys.includes(key));
};

const onlyPinned = (farm: FarmSettingsType): boolean =>
  farm.rows.some((row) => row.kind === FarmRowKind.LINKED && row.pinned_only);

export const pinnedOnlyChanged = (before: FarmSettingsType, farm: FarmSettingsType): boolean =>
  onlyPinned(before) !== onlyPinned(farm);

// ! The core's own rule (`FarmSettings::follow_pinned_only`), so the page shows and sends what the
// core will hold: the rows « Only my pinned campaigns » switches off, and gives back.
export const followPinnedOnly = (
  before: FarmSettingsType,
  farm: FarmSettingsType,
  setAside: FarmRowKind[],
  views: FarmRowViewsType,
): FarmRowKind[] => {
  const on = (rows: FarmRowType[], kind: FarmRowKind): boolean =>
    rows.some((row) => row.kind === kind && row.enabled);

  if (!onlyPinned(farm)) {
    if (onlyPinned(before)) {
      farm.rows = farm.rows.map((row) =>
        setAside.includes(row.kind) ? { ...row, enabled: true } : row,
      );
    }

    return [];
  }

  if (onlyPinned(before)) {
    return setAside.filter((kind) => !on(farm.rows, kind));
  }

  const switched = farm.rows
    .map((row) => row.kind)
    .filter((kind) => views[kind].setAsideByPins && (on(farm.rows, kind) || on(before.rows, kind)));

  farm.rows = farm.rows.map((row) =>
    views[row.kind].setAsideByPins ? { ...row, enabled: false } : row,
  );

  return switched;
};

type FarmRowViewsType = Record<FarmRowType["kind"], FarmRowViewType>;

const namedRows = (rows: FarmRowType[], views: FarmRowViewsType): string =>
  listAll(rows.map((row) => strong(views[row.kind].label())));

const setAsideRows = (farm: FarmSettingsType, views: FarmRowViewsType): FarmRowType[] =>
  farm.rows.filter((row) => views[row.kind].setAsideByPins);

// ! A row's « only pinned » hint, with the other rows on that take campaigns nobody pinned.
export const withOtherRowsOn = (
  hint: string,
  farm: FarmSettingsType,
  views: FarmRowViewsType,
): string => {
  const on = setAsideRows(farm, views).filter((row) => row.enabled);

  return on.length === 0
    ? hint
    : `${hint} ${t.farm_pinned_only_still({ rows: namedRows(on, views) })}`;
};

// ! What « Only my pinned campaigns » farms, as the rows it switches off stand now: off once it is
// chosen, unless the user turned one back on.
export const pinnedOnlyHint = (farm: FarmSettingsType, views: FarmRowViewsType): string => {
  const hint = t.farm_pinned_only_campaigns_hint();

  return onlyPinned(farm)
    ? withOtherRowsOn(hint, farm, views)
    : `${hint} ${t.farm_pinned_only_switches({ rows: namedRows(setAsideRows(farm, views), views) })}`;
};

const SUMMARY_ROWS = 3;

// ! « What to farm, in order » in one sentence: the first rows that take campaigns.
export const farmSummary = (
  account: AccountSnapshotType,
  views: Record<FarmRowKind, FarmRowViewType>,
): string => {
  const { rows, masters } = account.settings.farm;
  const labels = rows
    .filter((row) => {
      const view = views[row.kind];

      return farmRowTakes(row) && !farmRowPaused(view, masters) && !view.unavailable?.(account);
    })
    .map(({ kind }) => views[kind].label());

  if (labels.length === 0) {
    return t.farm_order_summary_none();
  }

  return orderSentence(
    labels.length > SUMMARY_ROWS
      ? [...labels.slice(0, SUMMARY_ROWS), t.order_summary_rest()]
      : labels,
  );
};
