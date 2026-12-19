// ! Kept apart from `demo.constants.ts` (which reads Vite's env) so the e2e data, run by Node,
// reads the same paces as the demo.
const SECONDS_PER_MINUTE = 60;

// ! The miner's own catalogue pace, signed in to the site, and the public API's anonymous allowance
// the demo shows once signed out (a real miner reads it from the API's `ratelimit-policy`).
export const DEMO_CATALOGUE_CADENCE_SECONDS = 2 * SECONDS_PER_MINUTE;
export const DEMO_ANONYMOUS_INTERVAL_SECONDS = 15 * SECONDS_PER_MINUTE;
