import type { FarmRowKind } from "../bindings/FarmRowKind";
import type { GlobalSettingsType } from "../bindings/GlobalSettingsType";
import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { AccountSource } from "../bindings/AccountSource";
import type { AccountStatus } from "../bindings/AccountStatus";
import type { CampaignType } from "../bindings/CampaignType";
import type { CatalogViewType } from "../bindings/CatalogViewType";
import type { ChallengeViewType } from "../bindings/ChallengeViewType";
import type { ErrorApiMessage } from "../bindings/ErrorApiMessage";
import type { FailingReadType } from "../bindings/FailingReadType";
import type { ImportTokensFlowViewType } from "../bindings/ImportTokensFlowViewType";
import type { AccountViewType } from "../bindings/AccountViewType";
import type { KickLoginStatusType } from "../bindings/KickLoginStatusType";
import type { MinerEventType } from "../bindings/MinerEventType";
import type { SnapshotType } from "../bindings/SnapshotType";
import { demoFixture } from "./demo-catalogue";
import { defaultGlobalSettings } from "./demo-fixtures";
import { liveCampaigns } from "./demo-live";
import { requestedScenario } from "./demo-scenario";
import { DEMO_CATALOGUE_CADENCE_SECONDS } from "./catalogue-pace.constants";
import { DEMO_MINER_NAME, DEMO_SYNC_MINUTES } from "./demo.constants";

export const DAY_MS = 86_400_000;
export const HOUR_MS = 3_600_000;
// ! Ample for the seeded history (~14 days across the richest accounts) plus a long live session.
export const JOURNAL_CAP = 2_000;

export type PointsSlotType = { login: string };

export type DemoAccountType = {
  id: string;
  login: string;
  displayName: string;
  nickname?: string;
  rowsSetAside?: FarmRowKind[];
  avatarUrl?: string;
  source: AccountSource;
  settings: AccountSettingsType;
  status: AccountStatus;
  problem?: ErrorApiMessage;
  failingRead?: FailingReadType;
  duplicateElsewhere?: boolean;
  pointsBalance: Record<string, number>;
  subscribedTo: Set<string>;
  level: number;
  progressXp: number;
  xpToNextLevel: number;
  totalXp: number;
  streakDays: number;
  challenges: ChallengeViewType[];
  dropsClaimed: number;
  pointsEarned: number;
  minutesWatched: number;
  journalRich: boolean;
  inventoryReadAt: number;
};

export const now = (): number => Date.now();
export const iso = (ms: number): string => new Date(ms).toISOString();

export type ListenersType = {
  onSnapshot: (snapshot: SnapshotType) => void;
  onEvent: (event: MinerEventType) => void;
  onConnection: (connected: boolean) => void;
  onSessionEnded: () => void;
};

export { CORE_LIMITS } from "../bindings/CoreLimitsCurrent";

type DemoStateType = {
  // ! The `?scenario=` the demo opened with (`demo-scenarios.ts`), else `null`.
  scenario: string | null;
  listeners: ListenersType | null;
  tickHandle: ReturnType<typeof setInterval> | undefined;
  liveHandle: ReturnType<typeof setInterval> | undefined;
  eventSeq: number;
  catalogCampaigns: CampaignType[];
  catalogMeta: CatalogViewType;
  starPrompt: boolean;
  welcomeDone: boolean;
  vaultUnlocked: boolean;
  journal: MinerEventType[];
  kickLogin: KickLoginStatusType;
  kickLoginTimer: ReturnType<typeof setTimeout> | undefined;
  site_account: AccountViewType<ErrorApiMessage>;
  pendingImport: ImportTokensFlowViewType | null;
  globalSettings: GlobalSettingsType;
  accounts: DemoAccountType[];
  outageTimer: ReturnType<typeof setTimeout> | undefined;
};

export const demo: DemoStateType = {
  scenario: requestedScenario(),
  listeners: null,
  tickHandle: undefined,
  liveHandle: undefined,
  eventSeq: 1,
  catalogCampaigns: liveCampaigns(demoFixture(now()), now()),
  catalogMeta: {
    read_at: iso(now()),
    updated_at: iso(now()),
    fetched_at: iso(now()),
    interval_seconds: DEMO_CATALOGUE_CADENCE_SECONDS,
    cadence_seconds: DEMO_CATALOGUE_CADENCE_SECONDS,
  },
  starPrompt: false,
  welcomeDone: true,
  vaultUnlocked: true,
  journal: [],
  kickLogin: { armed: false, refreshed: false },
  kickLoginTimer: undefined,
  site_account: {
    connection: { type: "CONNECTED" },
    sync_minutes: DEMO_SYNC_MINUTES,
    profile: { display_name: "Demo Viewer" },
    miner_name: DEMO_MINER_NAME,
  },
  pendingImport: null,
  globalSettings: defaultGlobalSettings(now()),
  accounts: [],
  outageTimer: undefined,
};
