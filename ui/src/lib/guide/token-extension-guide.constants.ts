import {
  CHROME_WEB_STORE_URL,
  FIREFOX_ADDON_URL,
  MINER_CONNECT_NAME,
} from "../../../../miner-connect/miner-connect.constants";
import { KICK_PROVIDER } from "../../../../miner-connect/protocol/providers/kick";
import { textVariables } from "../../../../miner-connect/texts";
import { CHROME, FIREFOX, type BrowserLogoType } from "../browsers/browsers.constants";
import { t } from "../i18n/i18n.svelte";
import { strong } from "../text.utils";
import type { StepGuideStepType } from "./step-guide.utils";

// ! What the pointer can rest on: a drawn element's `data-guide-target`, or a control of the
// drawing of Miner Connect's popup by its `data-action` (`MinerConnectPopup.svelte`).
export enum TokenExtensionGuideTarget {
  STORE_INSTALL = "store-install",
  BROWSER_ADD_EXTENSION = "browser-add-extension",
  CONNECT_BUTTON = "connect-button",
  SEND = "send",
  NEW_ACCOUNT = "new-account",
}

// ! The guide's steps in order, as `TOKEN_EXTENSION_GUIDE_STEPS` lists them.
export enum TokenExtensionGuideStep {
  STORE,
  BROWSER_INSTALL,
  CONNECT,
  SEND,
  ADDED,
}

// ! Which browser the guide draws: its store, its install prompt and its address bar.
export enum GuideBrowser {
  CHROME = "CHROME",
  FIREFOX = "FIREFOX",
}

// ! `address` is the store page's address as its drawn address bar shows it.
export type GuideBrowserType = {
  browser: GuideBrowser;
  logo: BrowserLogoType;
  label: () => string;
  address: string;
};

// ! The browsers the guide draws an install from their store for.
export const GUIDE_BROWSERS: readonly GuideBrowserType[] = [
  {
    browser: GuideBrowser.CHROME,
    logo: CHROME,
    label: () => t.login_extension_guide_steps_chrome(),
    store: CHROME_WEB_STORE_URL,
  },
  {
    browser: GuideBrowser.FIREFOX,
    logo: FIREFOX,
    label: () => t.login_extension_guide_steps_firefox(),
    store: FIREFOX_ADDON_URL,
  },
].map(({ store, ...browser }) => ({ ...browser, address: store.replace(/^https:\/\//u, "") }));

// ! The five steps: the store page, the browser's install prompt, « Add with Miner Connect » in
// Kick Miner, the popup on kick.com asking where to send the account, and the account in Kick
// Miner. Each step's beats move and click the pointer in turn.
export const TOKEN_EXTENSION_GUIDE_STEPS: readonly StepGuideStepType[] = [
  {
    caption: () => t.login_extension_guide_step_store({ name: MINER_CONNECT_NAME }),
    beats: [
      { atMs: 0, target: TokenExtensionGuideTarget.STORE_INSTALL },
      { atMs: 2200, target: TokenExtensionGuideTarget.STORE_INSTALL, click: true },
    ],
  },
  {
    caption: () => t.login_extension_guide_step_confirm(),
    beats: [
      { atMs: 0, target: TokenExtensionGuideTarget.BROWSER_ADD_EXTENSION },
      { atMs: 1900, target: TokenExtensionGuideTarget.BROWSER_ADD_EXTENSION, click: true },
    ],
  },
  {
    caption: () =>
      t.login_extension_guide_step_button({ button: strong(t.login_connect_button()) }),
    beats: [
      { atMs: 0, target: TokenExtensionGuideTarget.CONNECT_BUTTON },
      { atMs: 2100, target: TokenExtensionGuideTarget.CONNECT_BUTTON, click: true },
    ],
  },
  {
    caption: () =>
      t.login_extension_guide_step_send({
        send: strong(t.extension_send(textVariables(KICK_PROVIDER))),
      }),
    beats: [
      { atMs: 0, target: TokenExtensionGuideTarget.SEND },
      { atMs: 2000, target: TokenExtensionGuideTarget.SEND, click: true },
    ],
  },
  {
    caption: () => t.login_extension_guide_step_added(),
    beats: [{ atMs: 0, target: TokenExtensionGuideTarget.NEW_ACCOUNT }],
  },
];

// ! The fake values the guide's popup shows; never a real nonce.
export const GUIDE_FAKE_NONCE = "q3Vb0xTzM9cKsW1eLr7HnA2fYpJd8uGo";
export const GUIDE_FAKE_LOGIN = "newkickstreamer";

// ! The imitated browser, store and kick.com pages, not this app's theme: one neutral set, with
// each store's own button colour and Kick's green, written once.
export const GUIDE_COLORS = {
  "--guide-page": "#0f0f10",
  "--guide-chrome": "#1c1c1f",
  "--guide-bar": "#27272a",
  "--guide-store-page": "#ffffff",
  "--guide-store-text": "#18181b",
  "--guide-chrome-store": "#1a73e8",
  "--guide-firefox-store": "#0060df",
  "--guide-firefox-header": "#20123a",
  "--guide-kick-page": "#0b0e0f",
  "--guide-kick-panel": "#191b1f",
  "--guide-kick-green": "#53fc18",
} as const;
