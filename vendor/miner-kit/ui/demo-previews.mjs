// ! Writes the demo's notification previews (`ui/src/lib/demo/previews/<language>.json`): reads,
// through the app's own Vite build, the samples the demo's settings page would send and the demo
// Journal (`src/lib/demo/demo-preview-data.ts`), then has the miner's own code render them
// (`miner-core/examples/export-demo-previews.rs`), so each demo account previews its own campaign,
// channel and latest events.
// Usage, from the app's root: node vendor/miner-kit/ui/demo-previews.mjs [output folder, default the
// app's committed previews]
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createServer } from "vite";

const root = process.cwd();
const DATA_MODULE = "/src/lib/demo/demo-preview-data.ts";
const PREVIEWS = process.argv[2] ?? "ui/src/lib/demo/previews";

// ! The demo reads what its host page hands it (`window.__DEMO_…`) once, at load: none here, as a
// visit to the demo on its own.
globalThis.window = {};

const server = await createServer({
  root: join(root, "ui"),
  configFile: join(root, "vite.config.js"),
  mode: "demo",
  logLevel: "error",
  appType: "custom",
  server: { middlewareMode: true, hmr: false, ws: false },
});
const dir = mkdtempSync(join(tmpdir(), "demo-previews-"));
const data = join(dir, "data.json");
// ! One instant for the whole read: the demo dates its Journal and catalogue from `Date.now()` at
// each step, and two events that clock readings a millisecond apart put in either order made each
// run's previews differ from the committed ones.
const clock = Date.now;
const instant = clock();

Date.now = () => instant;

try {
  const { demoPreviewData } = await server.ssrLoadModule(DATA_MODULE);

  writeFileSync(data, JSON.stringify(await demoPreviewData()));
} finally {
  Date.now = clock;
  await server.close();
}

const cargo = spawnSync(
  "cargo",
  ["run", "--quiet", "-p", "miner-core", "--example", "export-demo-previews", "--", "messages", data, PREVIEWS],
  { stdio: "inherit" },
);

rmSync(dir, { recursive: true, force: true });
process.exit(cargo.status ?? 1);
