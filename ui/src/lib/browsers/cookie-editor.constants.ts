import { StoreBrowser, type StoreUrlsType } from "./store-browser.constants";

// ! Cookie-Editor, the open-source extension the add-account guide shows copying kick.com's
// session cookie: its name in every language, its site, and its two store pages.
export const COOKIE_EDITOR_NAME = "Cookie-Editor";
export const COOKIE_EDITOR_URL = "https://cookie-editor.com/";
export const COOKIE_EDITOR_STORES: StoreUrlsType = {
  [StoreBrowser.CHROME]:
    "https://chromewebstore.google.com/detail/cookie-editor/hlkenndednhfkekhgcdicdfddnkalmdm",
  [StoreBrowser.FIREFOX]: "https://addons.mozilla.org/firefox/addon/cookie-editor/",
};
