// ! The page the service worker shows when the app's server does not answer: the card of every
// screen shown instead of the dashboard (`components/layout/GateScreen.svelte`), drawn without the
// app's bundle. Only the app's name and its theme's colours are its own: the colours are read
// from the app's theme file, the texts from its messages, in every language.

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

// ! The theme's token blocks (`:root…{ --name: value; }`), as written: the page reads the same
// variables as the dashboard.
const themeBlocks = (themeFile) =>
  [...readFileSync(themeFile, "utf8").matchAll(/(^|\n)(:root[^{]*)\{([^}]*)\}/g)]
    .map(([, , selector, body]) => `${selector.trim()} {${body}}`)
    .join("\n");

const hasLight = (blocks) => blocks.includes('[data-theme="LIGHT"]');

const darkBackground = (blocks) => /--background:\s*([^;]+);/.exec(blocks)?.[1].trim() ?? "";

const page = ({ name, blocks }) => `<!doctype html>
<html lang="en" data-theme="DARK">
  <head>
    <meta charset="UTF-8" />
    <meta name="robots" content="noindex, nofollow" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0, viewport-fit=cover" />
    <meta name="color-scheme" content="${hasLight(blocks) ? "dark light" : "dark"}" />
    <meta name="theme-color" content="${darkBackground(blocks)}" />
    <link rel="icon" type="image/png" href="./favicon.png" />
    <title>${name}</title>
    <style>
${blocks}
      * {
        box-sizing: border-box;
      }
      html,
      body {
        height: 100%;
        margin: 0;
      }
      body {
        display: grid;
        place-items: center;
        padding: max(24px, env(safe-area-inset-top)) max(24px, env(safe-area-inset-right))
          max(24px, env(safe-area-inset-bottom)) max(24px, env(safe-area-inset-left));
        background: var(--background);
        color: var(--foreground);
        font: 14px/1.5 system-ui, -apple-system, "Segoe UI", Roboto, "Noto Sans", sans-serif;
      }
      main {
        display: flex;
        flex-direction: column;
        gap: 16px;
        width: 100%;
        max-width: 440px;
        padding: 28px;
        border: 1px solid var(--border);
        border-radius: var(--radius);
        background: var(--card);
        box-shadow: 0 10px 15px -3px rgb(0 0 0 / 10%), 0 4px 6px -4px rgb(0 0 0 / 10%);
        text-align: center;
      }
      img {
        align-self: center;
        width: 64px;
        height: 64px;
        image-rendering: pixelated;
      }
      h1 {
        margin: 0;
        font-size: 20px;
        line-height: 28px;
        font-weight: 600;
      }
      p {
        margin: 0;
        font-size: 13px;
        line-height: 20px;
        color: var(--muted-foreground);
      }
      button {
        height: 32px;
        padding: 0 10px;
        border: 0;
        border-radius: var(--radius);
        background: var(--primary);
        color: var(--primary-foreground);
        font: inherit;
        font-weight: 600;
        cursor: pointer;
      }
      button:focus-visible {
        outline: 2px solid var(--ring);
        outline-offset: 2px;
      }
    </style>
    <script src="./offline-texts.js" defer></script>
    <script src="./offline.js" defer></script>
  </head>
  <body>
    <main>
      <img src="./app-mark.svg" alt="" />
      <h1 id="title">No connection</h1>
      <p id="text">${name} cannot reach its server. Check the connection, then try again.</p>
      <button id="retry" type="button">Try again</button>
    </main>
  </body>
</html>
`;

const SCRIPT = `const TEXTS = self.OFFLINE_TEXTS ?? {};
const PREFIX = self.STORAGE_PREFIX ?? "";
const NAME = self.APP_NAME ?? "";

const recall = (key) => {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
};

const language = (() => {
  const shown = recall(\`\${PREFIX}language\`);

  if (shown && TEXTS[shown]) {
    return shown;
  }

  for (const tag of navigator.languages ?? [navigator.language]) {
    if (TEXTS[tag]) {
      return tag;
    }

    const base = tag.split("-")[0];
    const near = Object.keys(TEXTS).find((code) => code.split("-")[0] === base);

    if (near) {
      return near;
    }
  }

  return "en";
})();

const [title, text, retry] = TEXTS[language] ?? TEXTS.en ?? [];

if (title) {
  document.documentElement.lang = language;
  document.title = \`\${title} · \${NAME}\`;
  document.getElementById("title").textContent = title;
  document.getElementById("text").textContent = text;
  document.getElementById("retry").textContent = retry;
}

const theme = recall(\`\${PREFIX}theme\`);

if (theme) {
  document.documentElement.dataset.theme = theme;
}

document.getElementById("retry").addEventListener("click", () => location.reload());
`;

// ! `name`: the app's name; `messagesDir`: its 29 locales; `themeFile`: the CSS holding its theme's
// token blocks; `storagePrefix`: its storage keys' prefix, to read the language and theme last shown.
export const offlinePage = ({ name, messagesDir, themeFile, storagePrefix }) => ({
  name: "offline-page",
  apply: "build",
  generateBundle() {
    const texts = Object.fromEntries(
      readdirSync(messagesDir)
        .filter((file) => file.endsWith(".json"))
        .map((file) => {
          const messages = JSON.parse(readFileSync(join(messagesDir, file), "utf8"));

          return [
            file.slice(0, -".json".length),
            [messages.offline_title, messages.offline_text, messages.common_retry],
          ];
        }),
    );

    this.emitFile({
      type: "asset",
      fileName: "offline-texts.js",
      source: `self.OFFLINE_TEXTS = ${JSON.stringify(texts)};\nself.STORAGE_PREFIX = ${JSON.stringify(storagePrefix)};\nself.APP_NAME = ${JSON.stringify(name)};\n`,
    });
    this.emitFile({ type: "asset", fileName: "offline.js", source: SCRIPT });
    this.emitFile({
      type: "asset",
      fileName: "offline.html",
      source: page({ name, blocks: themeBlocks(themeFile) }),
    });
  },
});
