import packageJson from "../package.json";

// ! The extension's name in every language (`extension_name` in the miner's `messages/*.json`),
// for the miner's texts that name it.
export const MINER_CONNECT_NAME = "Miner Connect";

// ! Its user guide and threat model, in the miner's repository.
export const MINER_CONNECT_DOCS_PATH = "/blob/main/docs/MINER-CONNECT.md";

// ! Where a miner sends a user to install the extension: Firefox's page by the add-on's slug,
// Chrome's by the item id the Web Store gave at its first upload.
export const CHROME_WEB_STORE_URL =
  "https://chromewebstore.google.com/detail/ppndeohoekhljjjgbfiljineehcafmih";
export const FIREFOX_ADDON_URL = "https://addons.mozilla.org/firefox/addon/miner-connect/";

// ! The userscript, attached to every release of the miner: a userscript manager installs an
// address ending in `.user.js` and checks the same one for updates.
export const USERSCRIPT_FILE = "miner-connect.user.js";
export const USERSCRIPT_URL = `${packageJson.repository.url}/releases/latest/download/${USERSCRIPT_FILE}`;
