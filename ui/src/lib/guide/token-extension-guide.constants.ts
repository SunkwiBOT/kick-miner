import { ACCOUNT_TOKEN_NAME } from "../browsers/account-token.constants";
import { KICK_SITE } from "../browsers/kick-session.constants";
import { t } from "../i18n/i18n.svelte";
import { strong } from "../text.utils";
import { PASTE_STEP } from "./step-guide.constants";
import type { StepGuideStepType } from "./step-guide.utils";

// ! `data-guide-target` of every drawn element the pointer can rest on or click.
export enum TokenExtensionGuideTarget {
  STORE_INSTALL = "store-install",
  BROWSER_ADD_EXTENSION = "browser-add-extension",
  TOOLBAR_ICON = "toolbar-icon",
  COPY = "copy",
}

// ! The guide's steps in order, as `TOKEN_EXTENSION_GUIDE_STEPS` lists them.
export enum TokenExtensionGuideStep {
  STORE,
  BROWSER_INSTALL,
  OPEN,
  COPY,
  PASTE,
}

// ! The five steps: the store page, the browser's install prompt, the extension's icon on kick.com,
// « Copy » in its popup, and Kick Miner's own paste field. Each step's beats move and click the
// pointer in turn.
export const TOKEN_EXTENSION_GUIDE_STEPS: readonly StepGuideStepType[] = [
  {
    caption: () => t.login_extension_guide_step_store({ name: ACCOUNT_TOKEN_NAME }),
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
      t.login_extension_guide_step_open({ site: strong(KICK_SITE), name: ACCOUNT_TOKEN_NAME }),
    beats: [
      { atMs: 0, target: TokenExtensionGuideTarget.TOOLBAR_ICON },
      { atMs: 2100, target: TokenExtensionGuideTarget.TOOLBAR_ICON, click: true },
    ],
  },
  {
    caption: () => t.login_extension_guide_step_copy({ copy: strong(t.extension_copy()) }),
    beats: [
      { atMs: 0, target: TokenExtensionGuideTarget.COPY },
      { atMs: 2000, target: TokenExtensionGuideTarget.COPY, click: true },
    ],
  },
  PASTE_STEP,
];

// ! The account the drawn popup shows; never a real one.
export const GUIDE_FAKE_LOGIN = "newkickstreamer";
