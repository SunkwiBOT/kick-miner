import { PLATFORM_ACCOUNT_FIELDS_TO_OTHERS } from "../../platform/pages";
import { ApplyToOthers } from "./apply-to-others.constants";
import { AccountField, ChangeKind } from "./state.constants";

// ! The one list of what « Apply to other accounts » follows: every field of the save bar, then
// every change saved at once. A new field or change kind fails the type check until it is here.
export const ACCOUNT_FIELDS_TO_OTHERS: Record<AccountField, ApplyToOthers> = {
  [AccountField.PROXY]: ApplyToOthers.OWN_DATA,
  [AccountField.AUTO_CLAIM]: ApplyToOthers.BEHAVIOUR,
  [AccountField.SKIP_UNFINISHABLE]: ApplyToOthers.BEHAVIOUR,
  [AccountField.BONUS_CHESTS]: ApplyToOthers.BEHAVIOUR,
  [AccountField.STREAMERS_FIRST]: ApplyToOthers.BEHAVIOUR,
  [AccountField.SUBSCRIBER_PRIORITY]: ApplyToOthers.BEHAVIOUR,
  [AccountField.SYNC_ACCOUNT]: ApplyToOthers.BEHAVIOUR,
  ...PLATFORM_ACCOUNT_FIELDS_TO_OTHERS,
};

export const CHANGES_TO_OTHERS: Record<ChangeKind, ApplyToOthers> = {
  [ChangeKind.SETTINGS]: ApplyToOthers.BEHAVIOUR,
  [ChangeKind.STREAMER_ADDED]: ApplyToOthers.OWN_DATA,
  [ChangeKind.STREAMER_EDITED]: ApplyToOthers.BEHAVIOUR,
  [ChangeKind.STREAMER_GOALS]: ApplyToOthers.OWN_DATA,
  [ChangeKind.STREAMER_REMOVED]: ApplyToOthers.OWN_DATA,
  [ChangeKind.STREAMER_MOVED]: ApplyToOthers.OWN_DATA,
  [ChangeKind.STREAMER_ENABLED]: ApplyToOthers.BEHAVIOUR,
  [ChangeKind.STREAMER_DISABLED]: ApplyToOthers.BEHAVIOUR,
  [ChangeKind.STREAMERS_EDITED]: ApplyToOthers.BEHAVIOUR,
  [ChangeKind.STREAMERS_REMOVED]: ApplyToOthers.OWN_DATA,
  [ChangeKind.STREAMERS_IMPORTED]: ApplyToOthers.OWN_DATA,
  [ChangeKind.COPIED_DROPS]: ApplyToOthers.CHOSEN_ACCOUNTS,
  [ChangeKind.COPIED_POINTS]: ApplyToOthers.CHOSEN_ACCOUNTS,
  [ChangeKind.CAMPAIGN_MOVED]: ApplyToOthers.BEHAVIOUR,
  [ChangeKind.ORDER_RESET]: ApplyToOthers.BEHAVIOUR,
  [ChangeKind.IGNORED]: ApplyToOthers.BEHAVIOUR,
  [ChangeKind.UNIGNORED]: ApplyToOthers.BEHAVIOUR,
  [ChangeKind.SELECTED]: ApplyToOthers.BEHAVIOUR,
  [ChangeKind.UNSELECTED]: ApplyToOthers.BEHAVIOUR,
  [ChangeKind.PRIORITIZED]: ApplyToOthers.BEHAVIOUR,
  [ChangeKind.GAME_EXCLUDED]: ApplyToOthers.BEHAVIOUR,
  [ChangeKind.GAMES_EXCLUDED]: ApplyToOthers.BEHAVIOUR,
  [ChangeKind.FARM_ROW_MOVED]: ApplyToOthers.BEHAVIOUR,
  [ChangeKind.VIEWING_RULE_MOVED]: ApplyToOthers.BEHAVIOUR,
  [ChangeKind.SINGLE_PRIORITY_MOVED]: ApplyToOthers.BEHAVIOUR,
  [ChangeKind.SETTING_ON]: ApplyToOthers.BEHAVIOUR,
  [ChangeKind.SETTING_OFF]: ApplyToOthers.BEHAVIOUR,
  [ChangeKind.SETTING_VALUE]: ApplyToOthers.BEHAVIOUR,
  [ChangeKind.EXCLUSION_ADDED]: ApplyToOthers.BEHAVIOUR,
  [ChangeKind.EXCLUSION_CHANGED]: ApplyToOthers.BEHAVIOUR,
  [ChangeKind.EXCLUSION_REMOVED]: ApplyToOthers.BEHAVIOUR,
  [ChangeKind.CHOSEN_SETTING_ON]: ApplyToOthers.CHOSEN_ACCOUNTS,
  [ChangeKind.CHOSEN_SETTING_OFF]: ApplyToOthers.CHOSEN_ACCOUNTS,
  [ChangeKind.COPIED_SETTINGS]: ApplyToOthers.CHOSEN_ACCOUNTS,
  [ChangeKind.SETTINGS_IMPORTED]: ApplyToOthers.CHOSEN_ACCOUNTS,
};

export const offeredToOthers = (policy: ApplyToOthers): boolean =>
  policy === ApplyToOthers.BEHAVIOUR;
