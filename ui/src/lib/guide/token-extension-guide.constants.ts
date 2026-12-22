import {
  CHROME_WEB_STORE_URL,
  FIREFOX_ADDON_URL,
  MINER_CONNECT_NAME,
} from "../../../../miner-connect/miner-connect.constants";
import { KICK_PROVIDER } from "../../../../miner-connect/protocol/providers/kick";
import { textVariables } from "../../../../miner-connect/texts";
import { StoreBrowser, type StoreUrlsType } from "../browsers/store-browser.constants";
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

// ! Where Miner Connect installs from.
export const MINER_CONNECT_STORES: StoreUrlsType = {
  [StoreBrowser.CHROME]: CHROME_WEB_STORE_URL,
  [StoreBrowser.FIREFOX]: FIREFOX_ADDON_URL,
};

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
