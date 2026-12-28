import { COOKIE_EDITOR_NAME } from "../browsers/cookie-editor.constants";
import { KICK_SESSION_COOKIE, KICK_SITE } from "../browsers/kick-session.constants";
import { t } from "../i18n/i18n.svelte";
import { code, strong } from "../text.utils";
import { PASTE_STEP } from "./step-guide.constants";
import type { StepGuideStepType } from "./step-guide.utils";

// ! `data-guide-target` of every drawn element the pointer can rest on or click.
export enum CookieEditorGuideTarget {
  STORE_INSTALL = "store-install",
  BROWSER_ADD_EXTENSION = "browser-add-extension",
  TOOLBAR_ICON = "toolbar-icon",
  PANEL_THIS_SITE = "panel-this-site",
  BROWSER_ALLOW = "browser-allow",
  COOKIE_ROW = "cookie-row",
  COOKIE_VALUE = "cookie-value",
}

// ! The guide's steps in order, as `COOKIE_EDITOR_GUIDE_STEPS` lists them.
export enum CookieEditorGuideStep {
  STORE,
  BROWSER_INSTALL,
  TOOLBAR,
  PERMISSION,
  COOKIE_ROW,
  COPY,
  PASTE,
}

const cookie = code(KICK_SESSION_COOKIE);

// ! The seven steps: the store page, the browser's own install prompt, kick.com's toolbar,
// Cookie-Editor's permission request and the browser's matching prompt, the cookie list, the
// session cookie's value, and Kick Miner's own paste box. Each step's beats move and click the
// pointer in turn.
export const COOKIE_EDITOR_GUIDE_STEPS: readonly StepGuideStepType[] = [
  {
    caption: () => t.login_extension_guide_step_store({ name: COOKIE_EDITOR_NAME }),
    beats: [
      { atMs: 0, target: CookieEditorGuideTarget.STORE_INSTALL },
      { atMs: 2200, target: CookieEditorGuideTarget.STORE_INSTALL, click: true },
    ],
  },
  {
    caption: () => t.login_extension_guide_step_confirm(),
    beats: [
      { atMs: 0, target: CookieEditorGuideTarget.BROWSER_ADD_EXTENSION },
      { atMs: 1900, target: CookieEditorGuideTarget.BROWSER_ADD_EXTENSION, click: true },
    ],
  },
  {
    caption: () => t.cookie_tutorial_step_toolbar({ site: strong(KICK_SITE) }),
    beats: [
      { atMs: 0, target: CookieEditorGuideTarget.TOOLBAR_ICON },
      { atMs: 2100, target: CookieEditorGuideTarget.TOOLBAR_ICON, click: true },
    ],
  },
  {
    caption: () => t.cookie_tutorial_step_permission(),
    beats: [
      { atMs: 0, target: CookieEditorGuideTarget.PANEL_THIS_SITE },
      { atMs: 1400, target: CookieEditorGuideTarget.PANEL_THIS_SITE, click: true },
      { atMs: 1900, target: CookieEditorGuideTarget.BROWSER_ALLOW },
      { atMs: 3300, target: CookieEditorGuideTarget.BROWSER_ALLOW, click: true },
    ],
  },
  {
    caption: () => t.cookie_tutorial_step_cookie_row({ cookie }),
    beats: [
      { atMs: 0, target: CookieEditorGuideTarget.COOKIE_ROW },
      { atMs: 2200, target: CookieEditorGuideTarget.COOKIE_ROW, click: true },
    ],
  },
  {
    caption: () => t.cookie_tutorial_step_copy(),
    beats: [
      { atMs: 0, target: CookieEditorGuideTarget.COOKIE_VALUE },
      { atMs: 1700, target: CookieEditorGuideTarget.COOKIE_VALUE, click: true },
      { atMs: 2200, target: CookieEditorGuideTarget.COOKIE_VALUE },
      { atMs: 3500, target: CookieEditorGuideTarget.COOKIE_VALUE, click: true },
    ],
  },
  PASTE_STEP,
];

// ! kick.com's own cookie names, as Cookie-Editor lists them, so the drawing guides the real
// search; the session cookie among them.
export const GUIDE_COOKIE_NAMES = [
  "_cfuvid",
  "_iidt",
  "cookie_preferences_set_v1",
  "home_carousel_chat_expanded",
  "kick_session",
  "KP_UIDz",
  "KP_UIDz-ssn",
  KICK_SESSION_COOKIE,
  "tile_player_muted",
] as const;
