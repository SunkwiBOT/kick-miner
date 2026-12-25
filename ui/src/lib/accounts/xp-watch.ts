import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { t } from "../i18n/i18n.svelte";
import { changeAccounts, settingSwitched } from "../state/bulk.svelte";
import { AccountSettingsSection } from "../state/routes.constants";
import { openSetting } from "../state/section-spy.svelte";
import { Page } from "../state/state.constants";
import type { SettingOffType } from "./places.utils";

// ! The switch's row in the account's settings (`data-setting-row`).
export const XP_WATCH_ROW = "watch_idle_for_xp";

export const xpWatchOff = (account: AccountSnapshotType): SettingOffType | null =>
  account.settings.watch_idle_for_xp
    ? null
    : {
        setting: t.watch_for_xp_title(),
        open: () =>
          openSetting(
            Page.ACCOUNT_SETTINGS,
            AccountSettingsSection.ACCOUNT,
            XP_WATCH_ROW,
            account.id,
          ),
        turnOn: () =>
          void changeAccounts(
            [account.id],
            settingSwitched(t.watch_for_xp_title(), true),
            (settings) => (settings.watch_idle_for_xp = true),
          ),
      };
