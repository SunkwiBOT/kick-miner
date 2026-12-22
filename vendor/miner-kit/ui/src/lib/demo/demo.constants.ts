import type { MinerNameViewType } from "../bindings/MinerNameViewType";

// ! `npm run build:demo` only (`vite build --mode demo`). `MODE` is one of Vite's built-in env
// vars, always inlined as a string literal at build time (unlike a custom `VITE_*` flag, which
// stays a real object property and defeats dead-code elimination through an imported binding):
// every dynamic `import("../demo/...")` guards itself with this exact literal expression inline
// (`client.ts`, `main.ts`), so Rollup prunes the whole branch, and the chunk with it, when false.
export const DEMO_MODE = import.meta.env.MODE === "demo";

// ! How much faster than a real account progress, points and live events move.
export const DEMO_SPEED_MULTIPLIER = 5;

export const DEMO_TICK_MS = 2_000;
export const DEMO_LIVE_REFRESH_MS = 90_000;

// ! The core's `SYNC_INTERVAL`, which a real miner's account view carries.
export const DEMO_SYNC_MINUTES = 15;
// ! The demo's own installation on the site: its default name, never renamed yet.
export const DEMO_MINER_NAME: MinerNameViewType = { default_name: "Windows", max_length: 40 };
