import type { Snippet } from "svelte";

import type { IconName } from "../../../lib/icons.constants";
import type { AccountSettingsSection } from "../../../lib/state/routes.constants";

// ! A section of an account's settings page: its place in the summary and what it holds.
export type AccountSettingsSectionType = {
  key: AccountSettingsSection;
  label: () => string;
  icon: IconName;
  body: Snippet;
  // ! Removing the account: its summary entry is red, like every destructive action.
  danger?: boolean;
};
