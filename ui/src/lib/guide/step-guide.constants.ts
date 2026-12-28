import { CHROME, FIREFOX, type BrowserLogoType } from "../browsers/browsers.constants";
import { StoreBrowser, type StoreUrlsType } from "../browsers/store-browser.constants";
import { t } from "../i18n/i18n.svelte";
import type { StepGuideStepType } from "./step-guide.utils";

// ! A browser an animated guide draws: its store, its install prompt and its address bar.
export type GuideBrowserType = {
  browser: StoreBrowser;
  logo: BrowserLogoType;
  label: () => string;
};

export const GUIDE_BROWSERS: readonly GuideBrowserType[] = [
  {
    browser: StoreBrowser.CHROME,
    logo: CHROME,
    label: () => t.login_extension_guide_steps_chrome(),
  },
  {
    browser: StoreBrowser.FIREFOX,
    logo: FIREFOX,
    label: () => t.login_extension_guide_steps_firefox(),
  },
];

// ! Kick Miner's own paste field, the last step of every guide: what the pointer rests on there.
export enum PasteGuideTarget {
  FIELD = "paste-field",
  IMPORT_BUTTON = "import-button",
}

export const PASTE_STEP: StepGuideStepType = {
  caption: () => t.cookie_tutorial_step_paste(),
  beats: [
    { atMs: 0, target: PasteGuideTarget.FIELD },
    { atMs: 1400, target: PasteGuideTarget.FIELD, click: true },
    { atMs: 2000, target: PasteGuideTarget.IMPORT_BUTTON },
    { atMs: 3300, target: PasteGuideTarget.IMPORT_BUTTON, click: true },
  ],
};

// ! The fake value the drawing shows and copies; never a real token.
export const GUIDE_FAKE_SESSION_TOKEN = "kat_u8jzPde0lgxLd6GncfBAepfJBd0Kh8oOOL8dKLzd";

// ! A store page's address as a drawn address bar shows it.
export const storeAddress = (stores: StoreUrlsType, browser: StoreBrowser): string =>
  stores[browser].replace(/^https:\/\//u, "");

// ! The imitated browser, store and kick.com pages, not this app's theme: one neutral set, with
// each store's own button colour and Kick's green, written once.
const GUIDE_COLORS = {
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
  "--guide-popup": "#0e0e10",
  "--guide-twitch": "#9146ff",
} as const;

// ! The colours above as a stage's inline style.
export const GUIDE_COLORS_STYLE = Object.entries(GUIDE_COLORS)
  .map(([name, value]) => `${name}: ${value}`)
  .join("; ");

// ! The width every picture of a guide is drawn for: its texts fit there in every language.
export const GUIDE_STAGE_WIDTH_PX = 440;
