import { PLATFORM_DROPS_SWITCHES, PLATFORM_FARM_SWITCHES } from "../../platform/account-switches";
import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import { t } from "../i18n/i18n.svelte";
import { AccountSettingRow } from "../state/routes.constants";
import { AccountField } from "../state/state.constants";
import type { TextLinkType } from "../text.utils";
import { farmSwitches } from "./farm-switches";

// ! One on/off setting of an account, declared once for its row on the account's settings page and
// for the steps of adding an account.
export type AccountSwitchType = {
  // ! Its row (`data-setting-row`).
  key: string;
  field: AccountField;
  title: () => string;
  hint: () => string;
  // ! What its hint names (`linkMarker`), for this account.
  links?: (accountId: string) => TextLinkType[];
  on: (settings: AccountSettingsType) => boolean;
  set: (settings: AccountSettingsType, on: boolean) => void;
  // ! The switch above that rules it: off, this one is kept and dimmed.
  under?: (settings: AccountSettingsType) => boolean;
};

// ! Functions, not module-scope constants, as `farmSwitches`.
export const dropsSwitches = (): AccountSwitchType[] => [
  {
    key: "auto_claim",
    field: AccountField.AUTO_CLAIM,
    title: () => t.account_drops_auto_claim(),
    hint: () => t.drops_auto_claim_hint(),
    on: (settings) => settings.drops.auto_claim,
    set: (settings, on) => {
      settings.drops.auto_claim = on;
    },
  },
  {
    key: AccountSettingRow.SKIP_UNFINISHABLE,
    field: AccountField.SKIP_UNFINISHABLE,
    title: () => t.account_drops_skip_unfinishable(),
    hint: () => t.drops_skip_hint(),
    on: (settings) => settings.farm.skip_unfinishable,
    set: (settings, on) => {
      settings.farm.skip_unfinishable = on;
    },
  },
  {
    key: "streamers_first",
    field: AccountField.STREAMERS_FIRST,
    title: () => t.drops_streamers_first(),
    hint: () => t.drops_streamers_first_hint(),
    on: (settings) => settings.drops.streamers_first,
    set: (settings, on) => {
      settings.drops.streamers_first = on;
    },
  },
  ...PLATFORM_DROPS_SWITCHES,
];

export const setupSwitches = (): Pick<AccountSwitchType, "key" | "on" | "set">[] => [
  ...farmSwitches(),
  ...PLATFORM_FARM_SWITCHES,
  ...dropsSwitches(),
];
