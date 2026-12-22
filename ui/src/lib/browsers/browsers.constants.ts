import { t } from "../i18n/i18n.svelte";
import braveLogo from "./logos/brave.svg";
import chromeLogo from "./logos/chrome.svg";
import edgeLogo from "./logos/edge.svg";
import firefoxLogo from "./logos/firefox.svg";
import heliumLogo from "./logos/helium.svg";
import operaLogo from "./logos/opera.svg";
import vivaldiLogo from "./logos/vivaldi.svg";
import { StoreBrowser, type StoreUrlsType } from "./store-browser.constants";

export type BrowserLogoType = { name: string; src: string };

export type InstallSourceType = {
  label: () => string;
  url: string;
  logos: BrowserLogoType[];
};

export const CHROME: BrowserLogoType = { name: "Chrome", src: chromeLogo };
export const FIREFOX: BrowserLogoType = { name: "Firefox", src: firefoxLogo };

// ! An extension's store buttons, each with the logos of the browsers it serves.
export const installSources = (stores: StoreUrlsType): readonly InstallSourceType[] => [
  {
    label: () => t.login_extension_chrome_store(),
    url: stores[StoreBrowser.CHROME],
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
    url: stores[StoreBrowser.FIREFOX],
    logos: [FIREFOX],
  },
];
