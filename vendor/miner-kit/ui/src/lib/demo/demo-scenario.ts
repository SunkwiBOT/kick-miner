// ! The demo's scenarios: `?scenario=<name>` opens the demo in one state a visitor would otherwise
// have to reproduce by hand (signed out of the site, an account to sign in again, the dashboard
// offline…), so a screenshot can capture each one. The app's own demo puts its state there
// (`demo-scenarios.ts`); this module names the shared ones, reads the address and lists every
// scenario, with the screen that shows it, as `window.__DEMO_SCENARIOS__` for a capture tool.
import { forceBrowserNotificationAccess } from "../notifications/browser-notification.utils";
import {
  BrowserNotificationBlock,
  BrowserPermission,
} from "../notifications/browser-notifications.constants";
import { ACCOUNT_PAGES, ACCOUNT_PATH, PAGE_PATHS, Page } from "../state/state.constants";

export enum DemoScenario {
  SITE_UNREACHABLE = "site-unreachable",
  ACCOUNT_EXPIRED = "account-expired",
  ACCOUNT_LINK = "account-link",
  ACCOUNT_ERROR = "account-error",
  // ! The account also runs on another installation: its banner, its mark in the sidebar.
  ACCOUNT_ELSEWHERE = "account-elsewhere",
  NOTIFICATIONS_DENIED = "notifications-denied",
  NOTIFICATIONS_INSECURE = "notifications-insecure",
  MINER_OFFLINE = "miner-offline",
  CATALOGUE_ERROR = "catalogue-error",
  VAULT_LOCKED = "vault-locked",
  STARTUP_PROBLEM = "startup-problem",
}

export const DEMO_SCENARIO_PARAM = "scenario";

// ! The screen each shared scenario shows best.
export const DEMO_SCENARIO_PAGES: Record<DemoScenario, Page> = {
  [DemoScenario.SITE_UNREACHABLE]: Page.CATALOGUE,
  [DemoScenario.ACCOUNT_EXPIRED]: Page.ACCOUNT,
  [DemoScenario.ACCOUNT_LINK]: Page.ACCOUNT_DROPS,
  [DemoScenario.ACCOUNT_ERROR]: Page.ACCOUNT,
  [DemoScenario.ACCOUNT_ELSEWHERE]: Page.ACCOUNT,
  [DemoScenario.NOTIFICATIONS_DENIED]: Page.SETTINGS,
  [DemoScenario.NOTIFICATIONS_INSECURE]: Page.SETTINGS,
  [DemoScenario.MINER_OFFLINE]: Page.HOME,
  [DemoScenario.CATALOGUE_ERROR]: Page.CATALOGUE,
  [DemoScenario.VAULT_LOCKED]: Page.HOME,
  [DemoScenario.STARTUP_PROBLEM]: Page.HOME,
};

export type DemoScenarioType = { name: string; path: string };

declare global {
  // oxlint-disable-next-line typescript/consistent-type-definitions
  interface Window {
    __DEMO_SCENARIOS__?: DemoScenarioType[];
  }
}

// ! No address under `bun:test`: no scenario there.
export const requestedScenario = (): string | null =>
  typeof location === "undefined"
    ? null
    : new URLSearchParams(location.search).get(DEMO_SCENARIO_PARAM);

// ! Under the app's own root, without its base: the address a capture tool appends to it.
export const scenarioPath = (page: Page, login: string): string =>
  ACCOUNT_PAGES.has(page)
    ? `${ACCOUNT_PATH}/${encodeURIComponent(login)}${PAGE_PATHS[page]}`
    : PAGE_PATHS[page];

export const publishScenarios = (scenarios: DemoScenarioType[]): void => {
  window.__DEMO_SCENARIOS__ = scenarios;
};

// ! The browser's own part of a scenario: a browser that blocks the dashboard's notifications,
// or a dashboard opened over plain HTTP on the network, whatever this browser really allows.
export const applyBrowserScenario = (scenario: string | null): void => {
  if (scenario === DemoScenario.NOTIFICATIONS_DENIED) {
    forceBrowserNotificationAccess({ block: null, permission: BrowserPermission.DENIED });
  } else if (scenario === DemoScenario.NOTIFICATIONS_INSECURE) {
    forceBrowserNotificationAccess({
      block: BrowserNotificationBlock.INSECURE,
      permission: BrowserPermission.DEFAULT,
    });
  }
};
