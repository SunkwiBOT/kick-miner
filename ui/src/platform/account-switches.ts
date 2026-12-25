import type { AccountSwitchType } from "../lib/accounts/account-switches";
import { XP_WATCH_ROW } from "../lib/accounts/xp-watch";
import { t } from "../lib/i18n/i18n.svelte";
import { AccountField } from "../lib/state/state.constants";

// ! What an account farms besides its master switches: its level.
export const PLATFORM_FARM_SWITCHES: readonly AccountSwitchType[] = [
  {
    key: XP_WATCH_ROW,
    field: AccountField.WATCH_FOR_XP,
    title: () => t.watch_for_xp_title(),
    hint: () => t.watch_for_xp_hint(),
    on: (settings) => settings.watch_idle_for_xp,
    set: (settings, on) => {
      settings.watch_idle_for_xp = on;
    },
  },
  {
    key: "auto_open_cases",
    field: AccountField.AUTO_OPEN_CASES,
    title: () => t.auto_open_cases_title(),
    hint: () => t.auto_open_cases_hint(),
    on: (settings) => settings.auto_open_cases,
    set: (settings, on) => {
      settings.auto_open_cases = on;
    },
  },
];

export const PLATFORM_DROPS_SWITCHES: readonly AccountSwitchType[] = [];
