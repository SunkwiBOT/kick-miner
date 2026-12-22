import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { AppInfoType } from "../bindings/AppInfoType";
import type { AuthStatusType } from "../bindings/AuthStatusType";
import type { MinerEventType } from "../bindings/MinerEventType";
import type { SnapshotType } from "../bindings/SnapshotType";
import type { StartupProblemType } from "../bindings/StartupProblemType";
import { PLATFORM_APP_STATE, type PlatformAppStateType } from "../../platform/app-state";
import { Page } from "./state.constants";

// ! The item itself is never kept: a sheet names a campaign id or another item's key, SheetHost looks the live one up.
// Each opening stores a new record, so a dialog ties its own state to the record, never to the live item.
export type SheetType = { key: string; accountId: string | null };

// ! `dropId`: the reward the sheet was opened from, highlighted there.
export type CampaignSheetType = SheetType & { dropId: string | null };

type AuthStateType = AuthStatusType & { checked: boolean };

type AppStateType = PlatformAppStateType & {
  snapshot: SnapshotType | null;
  connected: boolean;
  page: Page;
  selectedAccount: string | null;
  info: AppInfoType | null;
  startupProblem: StartupProblemType | null;
  unreachable: boolean;
  auth: AuthStateType;
  loginDialog: boolean;
  accountDialog: boolean;
  signedInToast: boolean;
  closeDialog: boolean;
  feedbackDialog: boolean;
  campaignSheet: CampaignSheetType | null;
  navDrawer: boolean;
  liveEvents: MinerEventType[];
  statsCurveTarget: { accountId: string; channel: string; period: number } | null;
  revealPassword: boolean;
};

export const app = $state<AppStateType>({
  snapshot: null,
  connected: false,
  page: Page.HOME,
  selectedAccount: null,
  info: null,
  startupProblem: null,
  unreachable: false,
  auth: {
    authorized: false,
    public: false,
    via_header: false,
    header_user: null,
    header_name: null,
    ingress_trust: false,
    permissions: [],
    checked: false,
  },
  loginDialog: false,
  accountDialog: false,
  signedInToast: false,
  closeDialog: false,
  feedbackDialog: false,
  campaignSheet: null,
  navDrawer: false,
  liveEvents: [],
  statsCurveTarget: null,
  revealPassword: false,
  ...PLATFORM_APP_STATE,
});

export const account = (id: string | null): AccountSnapshotType | null =>
  app.snapshot?.accounts.find((a) => a.id === id) ?? null;
