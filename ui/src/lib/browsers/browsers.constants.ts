import { t } from "../i18n/i18n.svelte";
import {
  CHROME_WEB_STORE_URL,
  FIREFOX_ADDON_URL,
  USERSCRIPT_URL,
} from "../../../../miner-connect/miner-connect.constants";
import braveLogo from "./logos/brave.svg";
import chromeLogo from "./logos/chrome.svg";
import edgeLogo from "./logos/edge.svg";
import firefoxLogo from "./logos/firefox.svg";
import heliumLogo from "./logos/helium.svg";
import operaLogo from "./logos/opera.svg";
import scriptCatLogo from "./logos/scriptcat.png";
import tampermonkeyLogo from "./logos/tampermonkey.svg";
import violentmonkeyLogo from "./logos/violentmonkey.svg";
import vivaldiLogo from "./logos/vivaldi.svg";

// ! What Miner Connect installs from, each with the logos of what it serves: every Chromium
// browser takes the Chrome Web Store's extension, and a userscript manager the userscript.
export type BrowserLogoType = { name: string; src: string };

export type InstallSourceType = {
  label: () => string;
  url: string;
  hint?: () => string;
  logos: BrowserLogoType[];
};

export const CHROME: BrowserLogoType = { name: "Chrome", src: chromeLogo };
export const FIREFOX: BrowserLogoType = { name: "Firefox", src: firefoxLogo };

export const INSTALL_SOURCES: readonly InstallSourceType[] = [
  {
    label: () => t.login_extension_chrome_store(),
    url: CHROME_WEB_STORE_URL,
    logos: [
      CHROME,
      { name: "Brave", src: braveLogo },
      { name: "Edge", src: edgeLogo },
      { name: "Opera", src: operaLogo },
      { name: "Vivaldi", src: vivaldiLogo },
      { name: "Helium", src: heliumLogo },
    ],
  },
  {
    label: () => t.login_extension_firefox_store(),
    url: FIREFOX_ADDON_URL,
    logos: [FIREFOX],
  },
  {
    label: () => t.login_connect_userscript(),
    url: USERSCRIPT_URL,
    hint: () => t.login_connect_userscript_hint(),
    logos: [
      { name: "Tampermonkey", src: tampermonkeyLogo },
      { name: "ScriptCat", src: scriptCatLogo },
      { name: "Violentmonkey", src: violentmonkeyLogo },
    ],
  },
];
