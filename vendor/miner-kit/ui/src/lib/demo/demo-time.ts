import type { MinerEventType } from "../bindings/MinerEventType";

// ! An event of the demo's journal inside a query's period, both ends included.
export const inRange = (event: MinerEventType, sinceMs: number, untilMs: number): boolean => {
  const at = Date.parse(event.at);

  return at >= sinceMs && at <= untilMs;
};
