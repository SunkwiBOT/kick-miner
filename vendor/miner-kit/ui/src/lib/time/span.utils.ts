import { DAY_HOURS, MINUTE_MS } from "./time.constants";

// ! One rounding rule for every span the dashboard writes (« 3 d left », « ends in 3 d », « 2 h
// ago »): whole minutes to the nearest, then whole hours and days down, so two places never tell
// one date apart.
export type SpanType = { minutes: number; hours: number; days: number };

export const span = (ms: number): SpanType => {
  const minutes = Math.round(Math.abs(ms) / MINUTE_MS);
  const hours = Math.floor(minutes / 60);

  return { minutes, hours, days: Math.floor(hours / DAY_HOURS) };
};
