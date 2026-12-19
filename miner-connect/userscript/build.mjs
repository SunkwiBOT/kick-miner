// ! The userscript, from the repo root: `npm run userscript:build`. One self-contained file,
// `miner-connect/dist/miner-connect.user.js`, readable as shipped: its header, then the script
// with every language's texts. The browser extension itself is built elsewhere (closed source,
// `docs/MINER-CONNECT.md`).
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build as bundle } from "rolldown";

const HERE = dirname(fileURLToPath(import.meta.url));
const MINER_CONNECT = join(HERE, "..");
const ROOT = join(MINER_CONNECT, "..");
const DIST = join(MINER_CONNECT, "dist");

// ! A module of Miner Connect's sources, bundled to read its constants here.
const sourceModule = async (relative) => {
  const { output } = await bundle({
    input: join(MINER_CONNECT, relative),
    write: false,
    output: { format: "esm" },
  });

  return import(`data:text/javascript;base64,${Buffer.from(output[0].code).toString("base64")}`);
};

const { ExtensionText } = await sourceModule("texts.ts");
const { USERSCRIPT_FILE, USERSCRIPT_URL } = await sourceModule("miner-connect.constants.ts");

const packageJson = JSON.parse(readFileSync(join(ROOT, "package.json"), "utf8"));
const dataUrl = (file, type) =>
  `data:${type};base64,${readFileSync(join(ROOT, file)).toString("base64")}`;

const messagesOf = () =>
  Object.fromEntries(
    readdirSync(join(ROOT, "messages"))
      .filter((file) => file.endsWith(".json"))
      .map((file) => [
        file.slice(0, -".json".length),
        JSON.parse(readFileSync(join(ROOT, "messages", file), "utf8")),
      ]),
  );

// ! Userscript managers read `@name:<language>` and `@description:<language>` by these tags.
const header = (messages) => {
  const lines = [
    ["name", messages.en.extension_name],
    ["namespace", packageJson.repository.url],
    ["version", packageJson.version],
    ["description", messages.en.extension_userscript_summary],
    ...Object.entries(messages)
      .filter(([language]) => language !== "en")
      .map(([language, texts]) => [`description:${language}`, texts.extension_userscript_summary]),
    ["homepageURL", packageJson.repository.url],
    ["downloadURL", USERSCRIPT_URL],
    ["updateURL", USERSCRIPT_URL],
    ["license", packageJson.license],
    ["icon", dataUrl("miner-connect/icon-48.png", "image/png")],
    ["match", "https://kick.com/*"],
    ["run-at", "document-start"],
    ["noframes", ""],
    // ! Both APIs: Greasemonkey 3's `GM_*` and Greasemonkey 4's `GM.*`, so any manager runs it.
    ["grant", "GM_xmlhttpRequest"],
    ["grant", "GM_getValue"],
    ["grant", "GM_setValue"],
    ["grant", "GM_deleteValue"],
    ["grant", "GM.xmlHttpRequest"],
    ["grant", "GM.getValue"],
    ["grant", "GM.setValue"],
    ["grant", "GM.deleteValue"],
    // ! A miner can be anywhere: the managers that know `@connect` ask the user before the
    // first request to a host.
    ["connect", "127.0.0.1"],
    ["connect", "localhost"],
    ["connect", "*"],
  ];
  const width = Math.max(...lines.map(([key]) => key.length)) + 1;

  return [
    "// ==UserScript==",
    ...lines.map(([key, value]) => `// @${key.padEnd(width)}${value}`.trimEnd()),
    "// ==/UserScript==",
  ].join("\n");
};

export const buildUserscript = async () => {
  const messages = messagesOf();
  const texts = Object.fromEntries(
    Object.entries(messages).map(([language, values]) => [
      language,
      Object.fromEntries(Object.values(ExtensionText).map((key) => [key, values[key]])),
    ]),
  );
  const { output } = await bundle({
    input: join(HERE, "userscript.ts"),
    write: false,
    transform: {
      define: {
        USERSCRIPT_TEXTS: JSON.stringify(texts),
        USERSCRIPT_ICON: JSON.stringify(dataUrl("miner-connect/icon-48.png", "image/png")),
        USERSCRIPT_MINER_LOGO: JSON.stringify(dataUrl("ui/public/app-mark.svg", "image/svg+xml")),
        USERSCRIPT_MINER_URL: JSON.stringify(packageJson.repository.url),
      },
    },
    output: { format: "iife", minify: false },
  });
  const file = join(DIST, USERSCRIPT_FILE);

  mkdirSync(DIST, { recursive: true });
  writeFileSync(file, `${header(messages)}\n\n${output[0].code}`);

  return file;
};

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  process.stdout.write(`userscript written to ${await buildUserscript()}\n`);
}
