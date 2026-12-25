import { name as packageName } from "../../../package.json";
import { DataHost } from "../lib/bindings/DataHost";
import { ProxyTestTarget } from "../lib/bindings/ProxyTestTarget";
import { PartnerId } from "../lib/partner-ids.constants";
import type { SubPointsMultipliersType } from "../lib/points/points.utils";
import type { NamedToolType, OwnChannelType } from "../lib/brands/brands.constants";
import chromeWebStoreLogo from "../lib/browsers/logos/chrome-web-store.svg";
import cookieEditorLogo from "../lib/browsers/logos/cookie-editor.svg";
import { COOKIE_EDITOR_NAME, COOKIE_EDITOR_URL } from "../lib/browsers/cookie-editor.constants";
import { MINER_CONNECT_STORES } from "../lib/browsers/miner-connect.constants";
import { userStoreBrowser } from "../lib/browsers/store-browser.constants";
import minerConnectLogo from "../../../miner-connect/icon.svg";
import {
  CHROME_WEB_STORE_URL,
  MINER_CONNECT_NAME,
} from "../../../miner-connect/miner-connect.constants";

export const APP_TITLE = "Kick Miner";
// ! The package's name: a systemd install runs `/usr/local/bin/<name>` as the `<name>` service,
// and the build writes the boot scripts' storage keys from it (`vite.config.js`).
export const BINARY_NAME = packageName;
export const REPO_URL = "https://github.com/SunkwiBOT/kick-miner";
export const BRAND_TEXT_CLASS = "text-brand-kick";
// ! The proxy test's target for the platform itself, beside kick-alerts.com.
export const PROXY_TARGET = ProxyTestTarget.KICK;
// ! The address every read of an account goes to, which some networks alone block.
export const DATA_HOST = DataHost.WEB_KICK_COM;
export const PARTNER_IDS: readonly PartnerId[] = [PartnerId.KICK_ALERTS];
// ! Our own streaming channels a text may name, drawn as brands.
export const OWN_CHANNELS: readonly OwnChannelType[] = [];
// ! The two ways to add an account, Miner Connect and Cookie-Editor, and where Miner Connect
// installs from, drawn as brands wherever a text names them. Miner Connect links its page in the
// store of the browser in use.
export const NAMED_TOOLS: readonly NamedToolType[] = [
  {
    name: MINER_CONNECT_NAME,
    url: MINER_CONNECT_STORES[userStoreBrowser()],
    logo: minerConnectLogo,
    pixelated: true,
  },
  {
    name: "Chrome Web Store",
    url: CHROME_WEB_STORE_URL,
    logo: chromeWebStoreLogo,
    pixelated: false,
  },
  {
    name: COOKIE_EDITOR_NAME,
    url: COOKIE_EDITOR_URL,
    logo: cookieEditorLogo,
    pixelated: false,
  },
];
export const SITE_PARTNER = PartnerId.KICK_ALERTS;

export const KICK_CATEGORY_URL = "https://kick.com/category";
export const KICK_SEARCH_URL = "https://kick.com/search";

// ! Kick has no tiers: a subscriber gets 20 points every 5 minutes instead of 10.
export const SUB_POINTS_MULTIPLIERS: SubPointsMultipliersType = { min: 2, max: 2 };
