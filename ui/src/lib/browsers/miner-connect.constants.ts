import {
  CHROME_WEB_STORE_URL,
  FIREFOX_ADDON_URL,
} from "../../../../miner-connect/miner-connect.constants";
import { StoreBrowser, type StoreUrlsType } from "./store-browser.constants";

export const MINER_CONNECT_STORES: StoreUrlsType = {
  [StoreBrowser.CHROME]: CHROME_WEB_STORE_URL,
  [StoreBrowser.FIREFOX]: FIREFOX_ADDON_URL,
};
