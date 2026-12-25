import { FarmRowKind } from "../bindings/FarmRowKind";
import { ExclusionList } from "../bindings/ExclusionList";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { PLATFORM_STATE_SETTINGS } from "../../platform/campaign-views";
import { showSpotlight } from "../spotlight.svelte";
import { navigateTab } from "../state/router";
import {
  ACCOUNT_DROPS_TAB_PARAM,
  AccountDropsTab,
  AccountSettingRow,
  AccountSettingsSection,
} from "../state/routes.constants";
import { openSetting } from "../state/section-spy.svelte";
import { Page } from "../state/state.constants";
import { CampaignState } from "./campaign-groups.constants";
import type { AccountCampaignType } from "./campaign-groups.utils";
import { exclusionModule } from "./exclusions.utils";
import {
  openCampaignMaster,
  openCampaignMasters,
  openFarmRow,
  openFarmRows,
} from "./farm-switches";

export type OpenStateSettingType = (accountId: string, entry: AccountCampaignType) => void;

const openRow: OpenStateSettingType = (accountId, { row }) =>
  row ? openFarmRow(accountId, row) : openFarmRows(accountId);

const openExclusions: OpenStateSettingType = (accountId, { excludedBy }) => {
  navigateTab(
    Page.ACCOUNT_DROPS,
    ACCOUNT_DROPS_TAB_PARAM,
    AccountDropsTab.PRIORITIES_EXCLUSIONS,
    accountId,
  );
  void showSpotlight([exclusionModule(excludedBy?.list ?? ExclusionList.IGNORED)]);
};

// ! Each state a setting of the account decides, and the way to that setting. The others wait for
// something no setting changes (a subscription, a date, the platform's answer).
const STATE_SETTINGS: Partial<Record<CampaignState, OpenStateSettingType>> = {
  [CampaignState.IGNORED]: openExclusions,
  [CampaignState.FILTERED]: openExclusions,
  [CampaignState.UNFINISHABLE]: (accountId) =>
    openSetting(
      Page.ACCOUNT_SETTINGS,
      AccountSettingsSection.DROPS,
      AccountSettingRow.SKIP_UNFINISHABLE,
      accountId,
    ),
  [CampaignState.NOT_PINNED]: openRow,
  [CampaignState.NOT_LINKED]: (accountId) => openFarmRow(accountId, FarmRowKind.UNLINKED),
  [CampaignState.ROW_OFF]: openRow,
  [CampaignState.MASTER_OFF]: (accountId, { mastersOff = [] }) =>
    mastersOff.length === 1
      ? openCampaignMaster(accountId, mastersOff[0].key)
      : openCampaignMasters(accountId),
  ...PLATFORM_STATE_SETTINGS,
};

export const leftOutSetting = (
  account: AccountSnapshotType,
  entry: AccountCampaignType,
): (() => void) | null => {
  const open = STATE_SETTINGS[entry.state];

  return open ? () => open(account.id, entry) : null;
};
