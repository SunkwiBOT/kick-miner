import { svelte } from "@sveltejs/vite-plugin-svelte";
import tailwindcss from "@tailwindcss/vite";
import { defineConfig } from "vite";
import { paraglideVitePlugin } from "@inlang/paraglide-js";
import { uiOverlay } from "./vendor/miner-kit/ui/overlay.js";
import { buildVersion } from "./vendor/miner-kit/ui/build-version.mjs";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const devHost = process.env.TAURI_DEV_HOST;
const repoRoot = fileURLToPath(new URL(".", import.meta.url));
// ! The app's storage keys, as `storage.constants.ts` builds them from `BINARY_NAME`, the package's name.
const STORAGE_PREFIX = `${JSON.parse(readFileSync(join(repoRoot, "package.json"), "utf8")).name}.`;

const offlineTexts = () => ({
  name: "offline-texts",
  generateBundle() {
    const dir = fileURLToPath(new URL("./messages", import.meta.url));
    const texts = Object.fromEntries(
      readdirSync(dir)
        .filter((file) => file.endsWith(".json"))
        .map((file) => {
          const messages = JSON.parse(readFileSync(`${dir}/${file}`, "utf8"));

          return [
            file.slice(0, -".json".length),
            [messages.offline_title, messages.offline_text, messages.common_retry],
          ];
        }),
    );

    this.emitFile({
      type: "asset",
      fileName: "offline-texts.js",
      source: `self.OFFLINE_TEXTS = ${JSON.stringify(texts)};\nself.STORAGE_PREFIX = ${JSON.stringify(STORAGE_PREFIX)};\n`,
    });
  },
});

// ! `manifest.webmanifest` is a static `public/` file, copied as-is: its own absolute paths
// (`icons[].src`, `start_url`, `scope`, `id`) need the base path too, fixed up after the copy.
// `writeBundle` runs only once the build is written: a failed build reports its own error.
const fixManifestBase = (base) => ({
  name: "fix-manifest-base",
  apply: "build",
  writeBundle() {
    if (base === "/") {
      return;
    }

    const path = fileURLToPath(new URL("./ui/dist/manifest.webmanifest", import.meta.url));
    const manifest = JSON.parse(readFileSync(path, "utf8"));
    const withBase = (value) => (value.startsWith("/") ? `${base}${value.slice(1)}` : value);

    manifest.id = withBase(manifest.id);
    manifest.start_url = withBase(manifest.start_url);
    manifest.scope = withBase(manifest.scope);
    manifest.icons = manifest.icons.map((icon) => ({ ...icon, src: withBase(icon.src) }));
    writeFileSync(path, JSON.stringify(manifest));
  },
});

// ! `vite preview` serves the page with no `<base>`, unlike `miner-server` (`routes/assets.rs`):
// a deep SPA route loaded or reloaded directly there resolves `./assets/…` against the route
// itself, so each extra leading segment is tried away in turn until the real file is found. The
// app itself then sits at the origin root (`basePathOf`, `http.utils.ts`), as preview serves it.
const deepLinkAssets = () => ({
  name: "deep-link-assets",
  configurePreviewServer(server) {
    server.middlewares.use((req, _res, next) => {
      const [path, query = ""] = (req.url ?? "").split("?");
      const parts = path.split("/").filter(Boolean);

      for (let drop = 0; drop < parts.length; drop++) {
        const candidate = `/${parts.slice(drop).join("/")}`;

        if (existsSync(join(repoRoot, "ui/dist", candidate))) {
          req.url = query ? `${candidate}?${query}` : candidate;
          break;
        }
      }

      next();
    });
  },
});

export default defineConfig(({ mode }) => ({
  root: "ui",
  // ! `npm run build:demo` only (`vite build --mode demo`, `ui/.env.demo`): the public demo is
  // served by kick-alerts.com under this sub-path. Every other mode (Tauri, Docker, the bare server
  // binary) uses a relative base instead of an absolute one: the miner server writes the app's
  // own root into each page's `<base>` (`routes/assets.rs`), so a deep link's relative assets
  // resolve there; `vite preview` has no `<base>`, so `deepLinkAssets` above finds them by
  // retrying shorter paths instead.
  base: mode === "demo" ? "/kick-miner/demo/" : "./",
  define: {
    __APP_VERSION__: JSON.stringify(buildVersion(repoRoot, mode)),
  },
  plugins: [
    paraglideVitePlugin({
      project: fileURLToPath(new URL("./project.inlang", import.meta.url)),
      outdir: fileURLToPath(new URL("./ui/src/lib/paraglide", import.meta.url)),
      strategy: ["globalVariable", "baseLocale"],
      outputStructure: "locale-modules",
      emitTsDeclarations: true,
    }),
    uiOverlay([
      fileURLToPath(new URL("./ui/src", import.meta.url)),
      fileURLToPath(new URL("./vendor/miner-kit/ui/src", import.meta.url)),
    ]),
    tailwindcss(),
    svelte(),
    offlineTexts(),
    fixManifestBase(mode === "demo" ? "/kick-miner/demo/" : "./"),
    deepLinkAssets(),
  ],
  resolve: {
    alias: {
      // ! Swapped at the module-resolution level, not behind a runtime check: the real demo
      // backend (fixtures, live-API mapping) and banner then never enter the normal or Tauri
      // build's module graph at all, guaranteed regardless of what the minifier can prove dead.
      "$demo-runtime": fileURLToPath(
        new URL(
          mode === "demo"
            ? "./ui/src/lib/demo/demo-backend.ts"
            : "./vendor/miner-kit/ui/src/lib/demo/demo-noop.ts",
          import.meta.url,
        ),
      ),
      "$demo-banner": fileURLToPath(
        new URL(
          mode === "demo"
            ? "./vendor/miner-kit/ui/src/components/layout/DemoBanner.svelte"
            : "./vendor/miner-kit/ui/src/components/layout/NoopBanner.svelte",
          import.meta.url,
        ),
      ),
    },
  },
  clearScreen: false,
  server: {
    port: 5173,
    strictPort: true,
    host: devHost || false,
    hmr: devHost ? { protocol: "ws", host: devHost, port: 1421 } : undefined,
    watch: { ignored: ["**/src-tauri/**", "**/target/**"] },
    proxy: {
      "/api": { target: process.env.MINER_PROXY ?? "http://127.0.0.1:8080", ws: true },
    },
  },
  envPrefix: ["VITE_", "TAURI_ENV_*"],
  build: {
    outDir: "dist",
    chunkSizeWarningLimit: 1000,
    emptyOutDir: true,
    target: process.env.TAURI_ENV_PLATFORM === "windows" ? "chrome105" : "safari16.4",
    minify: !process.env.TAURI_ENV_DEBUG,
    sourcemap: Boolean(process.env.TAURI_ENV_DEBUG),
    // ! A small font would become a `data:` URI, which `font-src 'self'` in the app's CSP refuses.
    assetsInlineLimit: (filePath) => (filePath.endsWith(".woff2") ? false : undefined),
  },
}));
