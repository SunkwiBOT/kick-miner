// ! The two stores an extension of the add-account ways installs from: every Chromium browser
// takes the Chrome Web Store's, Firefox its own. Apart from the browsers' labels: the platform's
// constants read these at load, before the translations exist.
export enum StoreBrowser {
  CHROME = "CHROME",
  FIREFOX = "FIREFOX",
}

export type StoreUrlsType = Record<StoreBrowser, string>;

// ! The desktop app's own window is never Firefox: it gets the Chrome Web Store.
export const userStoreBrowser = (): StoreBrowser =>
  navigator.userAgent.includes("Firefox") ? StoreBrowser.FIREFOX : StoreBrowser.CHROME;
