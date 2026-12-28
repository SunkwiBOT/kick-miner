// ! Kick Miner's part of the demo's scenarios (`demo-scenario.ts`): what each one changes in the
// demo's state, and the screen that shows it. `?scenario=<name>` picks one at load; the list goes
// to `window.__DEMO_SCENARIOS__` for a capture tool.
import { AccountConnectionKind } from "../bindings/AccountConnectionKind";
import { AccountRead } from "../bindings/AccountRead";
import { AccountStatus } from "../bindings/AccountStatus";
import type { CampaignType } from "../bindings/CampaignType";
import type { CatalogViewType } from "../bindings/CatalogViewType";
import { ErrorApiMessage } from "../bindings/ErrorApiMessage";
import { PasswordOrigin } from "../bindings/PasswordOrigin";
import type { StartupProblemType } from "../bindings/StartupProblemType";
import type { Page } from "../state/state.constants";
import { MINUTE_MS } from "../time/time.constants";
import {
  DEMO_SCENARIO_PAGES,
  DemoScenario,
  applyBrowserScenario,
  publishScenarios,
  scenarioPath,
} from "./demo-scenario";
import {
  DEMO_ANONYMOUS_INTERVAL_SECONDS,
  DEMO_CATALOGUE_CADENCE_SECONDS,
} from "./catalogue-pace.constants";
import { DAY_MS, HOUR_MS, type DemoAccountType, demo, iso, now } from "./demo-state";

export type FarmedCampaignType = { campaign: CampaignType; remainingMinutes: number };

type FarmedType = (account: DemoAccountType) => FarmedCampaignType | null;

type ScenarioType = {
  apply: () => void;
  // ! What it changes in the catalogue, again each time that one is read anew.
  catalogue?: (farmed: FarmedType) => void;
  account: () => DemoAccountType;
  page: Page;
};

const SCENARIO_PROFILE = { display_name: "Demo Viewer" };
const DEMO_DATA_DIR = "/data";

const firstAccount = (): DemoAccountType => demo.accounts[0];

const accountWith = (match: (account: DemoAccountType) => boolean): DemoAccountType =>
  demo.accounts.find(match) ?? firstAccount();

const shown = (scenario: DemoScenario, apply: () => void = () => {}): ScenarioType => ({
  apply,
  account: firstAccount,
  page: DEMO_SCENARIO_PAGES[scenario],
});

// ! Each scenario's change to the demo's state, made once at load, and the account its screen
// shows. A campaign Kick holds until the game account is linked is in the catalogue itself.
const SCENARIOS: Record<DemoScenario, ScenarioType> = {
  [DemoScenario.SITE_UNREACHABLE]: shown(DemoScenario.SITE_UNREACHABLE, () => {
    demo.site_account = {
      connection: {
        type: "UNREACHABLE",
        since: iso(now() - HOUR_MS),
        last_catalogue_at: iso(now() - HOUR_MS),
        signed_in: true,
      },
      sync_minutes: demo.site_account.sync_minutes,
      profile: SCENARIO_PROFILE,
      miner_name: demo.site_account.miner_name,
    };
  }),
  [DemoScenario.ACCOUNT_EXPIRED]: {
    apply: () => {},
    account: () => accountWith((account) => account.status === AccountStatus.LOGIN_REQUIRED),
    page: DEMO_SCENARIO_PAGES[DemoScenario.ACCOUNT_EXPIRED],
  },
  [DemoScenario.ACCOUNT_LINK]: shown(DemoScenario.ACCOUNT_LINK),
  [DemoScenario.ACCOUNT_ERROR]: shown(DemoScenario.ACCOUNT_ERROR, () => {
    const account = firstAccount();

    account.problem = ErrorApiMessage.KICK_UNAVAILABLE;
    account.failingRead = {
      read: AccountRead.INVENTORY,
      since: iso(now() - 26 * MINUTE_MS),
      tried_at: iso(now() - 2 * MINUTE_MS),
      next_try_at: iso(now() + 3 * MINUTE_MS),
    };
  }),
  [DemoScenario.ACCOUNT_ELSEWHERE]: shown(DemoScenario.ACCOUNT_ELSEWHERE, () => {
    firstAccount().duplicateElsewhere = true;
  }),
  [DemoScenario.CAMPAIGN_RESCUED]: {
    ...shown(DemoScenario.CAMPAIGN_RESCUED, () => {
      firstAccount().settings.farm.campaign_order = [];
    }),
    // ! Time enough for it now, too little once another is farmed first; the others can all wait.
    catalogue: (farmed) => {
      const rescued = farmed(firstAccount());

      if (!rescued) {
        return;
      }

      const end = now() + rescued.remainingMinutes * MINUTE_MS + HOUR_MS / 2;

      for (const campaign of demo.catalogCampaigns) {
        campaign.ends_at = iso(
          campaign === rescued.campaign
            ? end
            : Math.max(Date.parse(campaign.ends_at), end + 7 * DAY_MS),
        );
      }
    },
  },
  [DemoScenario.NOTIFICATIONS_DENIED]: shown(DemoScenario.NOTIFICATIONS_DENIED, () => {
    demo.globalSettings.notifications.browser = true;
  }),
  [DemoScenario.NOTIFICATIONS_INSECURE]: shown(DemoScenario.NOTIFICATIONS_INSECURE, () => {
    demo.globalSettings.notifications.browser = true;
  }),
  [DemoScenario.MINER_OFFLINE]: shown(DemoScenario.MINER_OFFLINE),
  [DemoScenario.CATALOGUE_ERROR]: shown(DemoScenario.CATALOGUE_ERROR),
  [DemoScenario.VAULT_LOCKED]: shown(DemoScenario.VAULT_LOCKED, () => {
    demo.vaultUnlocked = false;
  }),
  [DemoScenario.STARTUP_PROBLEM]: shown(DemoScenario.STARTUP_PROBLEM),
  [DemoScenario.FIRST_PASSWORD]: shown(DemoScenario.FIRST_PASSWORD),
};

const isScenario = (name: string | null): name is DemoScenario =>
  name !== null && Object.hasOwn(SCENARIOS, name);

export const applyScenarioCatalogue = (farmed: FarmedType): void => {
  if (isScenario(demo.scenario)) {
    SCENARIOS[demo.scenario].catalogue?.(farmed);
  }
};

export const startScenario = (farmed: FarmedType): void => {
  if (isScenario(demo.scenario)) {
    SCENARIOS[demo.scenario].apply();
  }

  applyScenarioCatalogue(farmed);
  applyBrowserScenario(demo.scenario);
  publishScenarios(
    Object.entries(SCENARIOS).map(([name, scenario]) => ({
      name,
      path: scenarioPath(scenario.page, scenario.account().login),
    })),
  );
};

export const scenarioConnected = (): boolean => demo.scenario !== DemoScenario.MINER_OFFLINE;

export const scenarioRescues = (account: DemoAccountType): boolean =>
  demo.scenario === DemoScenario.CAMPAIGN_RESCUED && account.settings.farm.rescue_ending;

export const scenarioCatalogue = (): boolean => demo.scenario !== DemoScenario.CATALOGUE_ERROR;

// ! Signed in, the miner's own pace; signed out or the site away, the anonymous allowance.
export const scenarioCatalogView = (meta: CatalogViewType): CatalogViewType => ({
  ...meta,
  interval_seconds:
    demo.site_account.connection.type === AccountConnectionKind.CONNECTED
      ? DEMO_CATALOGUE_CADENCE_SECONDS
      : DEMO_ANONYMOUS_INTERVAL_SECONDS,
  cadence_seconds: DEMO_CATALOGUE_CADENCE_SECONDS,
  problem:
    demo.scenario === DemoScenario.CATALOGUE_ERROR
      ? ErrorApiMessage.ACCOUNT_UNREACHABLE
      : meta.problem,
});

export const scenarioStartupProblem = (): StartupProblemType | null =>
  demo.scenario === DemoScenario.STARTUP_PROBLEM
    ? {
        code: ErrorApiMessage.NEWER_DATA,
        detail: "the data folder was written by a newer version",
        data_dir: DEMO_DATA_DIR,
        version: __APP_VERSION__,
      }
    : null;

export const scenarioPassword = (): PasswordOrigin =>
  demo.scenario === DemoScenario.FIRST_PASSWORD ? PasswordOrigin.TO_CHOOSE : PasswordOrigin.CHOSEN;
