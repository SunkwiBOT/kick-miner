import { name as packageName } from "../../../package.json";
import { ProxyTestTarget } from "../lib/bindings/ProxyTestTarget";
import { PartnerId } from "../lib/partner-ids.constants";
import type { SubPointsMultipliersType } from "../lib/points/points.utils";
import type { NamedToolType, OwnChannelType } from "../lib/brands/brands.constants";
import chromeWebStoreLogo from "../lib/browsers/logos/chrome-web-store.svg";
import scriptCatLogo from "../lib/browsers/logos/scriptcat.png";
import tampermonkeyLogo from "../lib/browsers/logos/tampermonkey.svg";
import violentmonkeyLogo from "../lib/browsers/logos/violentmonkey.svg";
import minerConnectLogo from "../../../miner-connect/icon.svg";
import {
  CHROME_WEB_STORE_URL,
  MINER_CONNECT_DOCS_PATH,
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
export const PARTNER_IDS: readonly PartnerId[] = [PartnerId.KICK_ALERTS];
// ! Our own streaming channels a text may name, drawn as brands.
export const OWN_CHANNELS: readonly OwnChannelType[] = [];
// ! Miner Connect, where it installs from and the userscript managers that run it, drawn as
// brands wherever a text names them. The Chrome Web Store links Miner Connect's listing.
export const NAMED_TOOLS: readonly NamedToolType[] = [
  {
    name: MINER_CONNECT_NAME,
    url: `${REPO_URL}${MINER_CONNECT_DOCS_PATH}`,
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
    name: "Tampermonkey",
    url: "https://www.tampermonkey.net/",
    logo: tampermonkeyLogo,
    pixelated: false,
  },
  { name: "ScriptCat", url: "https://scriptcat.org/", logo: scriptCatLogo, pixelated: false },
  {
    name: "Violentmonkey",
    url: "https://violentmonkey.github.io/",
    logo: violentmonkeyLogo,
    pixelated: false,
  },
];
export const SITE_PARTNER = PartnerId.KICK_ALERTS;

export const KICK_CATEGORY_URL = "https://kick.com/category";
export const KICK_SEARCH_URL = "https://kick.com/search";

// ! Kick has no tiers: a subscriber gets 20 points every 5 minutes instead of 10.
export const SUB_POINTS_MULTIPLIERS: SubPointsMultipliersType = { min: 2, max: 2 };
