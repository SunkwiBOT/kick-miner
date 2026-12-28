import { StoreBrowser, type StoreUrlsType } from "./store-browser.constants";

// ! Account Token, our own extension, which shows a signed-in user their session token to copy: its
// name in every language, and its two store pages (Firefox's keeps the add-on's first slug).
export const ACCOUNT_TOKEN_NAME = "Account Token";
export const ACCOUNT_TOKEN_STORES: StoreUrlsType = {
  [StoreBrowser.CHROME]:
    "https://chromewebstore.google.com/detail/ppndeohoekhljjjgbfiljineehcafmih",
  [StoreBrowser.FIREFOX]: "https://addons.mozilla.org/firefox/addon/miner-connect/",
};
