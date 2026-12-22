import { CHROME, FIREFOX, type BrowserLogoType } from "../browsers/browsers.constants";
import { StoreBrowser, type StoreUrlsType } from "../browsers/store-browser.constants";
import { t } from "../i18n/i18n.svelte";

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
} as const;

// ! The colours above as a stage's inline style.
export const GUIDE_COLORS_STYLE = Object.entries(GUIDE_COLORS)
  .map(([name, value]) => `${name}: ${value}`)
  .join("; ");
