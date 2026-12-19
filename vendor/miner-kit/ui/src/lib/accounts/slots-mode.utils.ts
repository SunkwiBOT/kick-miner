import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import { SlotPurposeKind } from "../bindings/SlotPurposeKind";
import type { SlotsMode } from "../bindings/SlotsMode";
import { t } from "../i18n/i18n.svelte";
import { PLATFORM_SLOTS_MODES } from "../../platform/farm";
import { farmsCampaigns, farmsPoints } from "./farm-switches";

// ! An account's watch-slot choice (`AccountSettings.slots_mode`): the app lists which of the
// three values it offers (a platform whose single live session caps it has no `TWO_POINTS_CHANNELS`).
export type SlotsModeViewType = {
  value: SlotsMode;
  title: () => string;
  description: () => string;
  // ! The sentence above the choices while this value is chosen: how many channels it watches
  // for what, its numbers from the core's own limit.
  summary: () => string;
};

// ! A function, not a module-scope constant: this module and the app's `platform/farm` import
// each other (through `farm-edits.ts`), and a bundler is free to place this module's statements
// before `platform/farm`'s own, which would freeze a snapshot of `PLATFORM_SLOTS_MODES` taken
// before it is assigned. Reading it lazily, once every module has finished loading, is always safe.
export const slotsModes = (): readonly SlotsModeViewType[] => PLATFORM_SLOTS_MODES;

export type SinglePriorityRowViewType = {
  value: SlotPurposeKind;
  title: () => string;
  description: () => string;
  // ! Whether this side has anything to try at all right now, from its master switches: the
  // priority only orders what is already enabled, never overrides it.
  enabled: (settings: AccountSettingsType) => boolean;
};

// ! `SlotsMode.SINGLE_CHANNEL`'s priority list: the row's own wording (a platform's Drops row may
// hold no badges) lives in each app's own messages, the two rows and their enabled state are generic.
export const SINGLE_PRIORITY_ROWS: readonly SinglePriorityRowViewType[] = [
  {
    value: SlotPurposeKind.DROP,
    title: () => t.single_priority_drops_title(),
    description: () => t.single_priority_drops_hint(),
    enabled: (settings) => farmsCampaigns(settings),
  },
  {
    value: SlotPurposeKind.POINTS,
    title: () => t.single_priority_points_title(),
    description: () => t.single_priority_points_hint(),
    enabled: (settings) => farmsPoints(settings),
  },
];

export const singlePriorityRow = (kind: SlotPurposeKind): SinglePriorityRowViewType =>
  SINGLE_PRIORITY_ROWS.find((row) => row.value === kind) ?? SINGLE_PRIORITY_ROWS[0];
