import { t } from "../i18n/i18n.svelte";
import { AccountSettingsSection } from "../state/routes.constants";
import type { SettingsPart } from "./settings-file";

const PART_LABELS: Record<SettingsPart, () => string> = {
  [AccountSettingsSection.ACCOUNT]: () => t.common_account(),
  [AccountSettingsSection.SLOTS]: () => t.account_slots_title(),
  [AccountSettingsSection.DROPS]: () => t.settings_section_account_drops(),
  [AccountSettingsSection.POINTS]: () => t.settings_section_account_points(),
  [AccountSettingsSection.EXCLUSIONS]: () => t.settings_section_account_exclusions(),
};

export const settingsPartLabel = (part: SettingsPart): string => PART_LABELS[part]();
