import type { SettingsFileKey, SettingsPart } from "../lib/accounts/settings-file";
import { AccountSettingsSection } from "../lib/state/routes.constants";

// ! The part of a settings file each setting goes with: the section of the account's settings page
// it is found in, or that its own page belongs to.
export const PLATFORM_SETTINGS_PARTS: Record<SettingsFileKey, SettingsPart> = {
  farm: AccountSettingsSection.DROPS,
  drops: AccountSettingsSection.DROPS,
  channel_points: AccountSettingsSection.POINTS,
  exclusions: AccountSettingsSection.EXCLUSIONS,
  slots_mode: AccountSettingsSection.SLOTS,
  single_priority: AccountSettingsSection.SLOTS,
  watch_idle_for_xp: AccountSettingsSection.ACCOUNT,
  auto_open_cases: AccountSettingsSection.ACCOUNT,
  sync_account: AccountSettingsSection.ACCOUNT,
};

// ! A Kick sign-in is never renewed: the same one works on several computers.
export const SIGN_IN_ON_ONE_COMPUTER: boolean = false;
