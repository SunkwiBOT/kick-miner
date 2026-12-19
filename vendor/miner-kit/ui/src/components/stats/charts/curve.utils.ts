import type { MinerEventType } from "../../../lib/bindings/MinerEventType";
import type { StatsCurveMarkerType, StatsCurveViewType } from "../stats.types";

export type CurvePointType = { ms: number; balance: number };

export type CurveMarkedEventType = {
  ms: number;
  event: MinerEventType;
  marker: StatsCurveMarkerType;
};

// ! Marked events close enough on screen to overlap, shown as one dot with their count.
export type CurveClusterType = { x: number; items: CurveMarkedEventType[] };

export const curvePoints = (events: readonly MinerEventType[]): CurvePointType[] =>
  events
    .flatMap((event) => {
      const balance = event.context.balance;

      return balance === undefined ? [] : [{ ms: Date.parse(event.at), balance }];
    })
    .sort((a, b) => a.ms - b.ms);

// ! The index of the last item at or before `ms` in a list sorted by time, or -1 when none is.
export const lastIndexAtOrBefore = <T extends { ms: number }>(
  sorted: readonly T[],
  ms: number,
): number => {
  let low = 0;
  let high = sorted.length;

  while (low < high) {
    const middle = (low + high) >> 1;

    if (sorted[middle].ms <= ms) {
      low = middle + 1;
    } else {
      high = middle;
    }
  }

  return low - 1;
};

// ! The balance holds between two events: the one at or before `ms`, else the first known.
export const balanceAt = (points: readonly CurvePointType[], ms: number): number => {
  const index = lastIndexAtOrBefore(points, ms);

  return points[Math.max(0, index)]?.balance ?? 0;
};

// ! The points inside the view, plus the one just outside each edge so the line reaches them.
export const pointsInView = (
  points: readonly CurvePointType[],
  view: StatsCurveViewType,
): CurvePointType[] => {
  const first = Math.max(0, lastIndexAtOrBefore(points, view.start));
  const last = Math.min(points.length - 1, lastIndexAtOrBefore(points, view.end) + 1);

  return points.slice(first, last + 1);
};

// ! Greedy from the left: a marker joins the group while it sits within `gapPx` of the group's first one.
export const clusterMarkers = (
  marked: readonly CurveMarkedEventType[],
  xOf: (ms: number) => number,
  gapPx: number,
): CurveClusterType[] => {
  const clusters: { firstX: number; items: CurveMarkedEventType[] }[] = [];

  for (const item of [...marked].sort((a, b) => a.ms - b.ms)) {
    const x = xOf(item.ms);
    const open = clusters.at(-1);

    if (open && x - open.firstX < gapPx) {
      open.items.push(item);
    } else {
      clusters.push({ firstX: x, items: [item] });
    }
  }

  return clusters.map(({ items }) => ({
    x: items.reduce((sum, item) => sum + xOf(item.ms), 0) / items.length,
    items,
  }));
};

// ! A zoom is kept inside the period and never narrower than `minSpan`, widened around its middle.
export const clampView = (
  view: StatsCurveViewType,
  domain: StatsCurveViewType,
  minSpan: number,
): StatsCurveViewType => {
  const span = Math.min(domain.end - domain.start, Math.max(minSpan, view.end - view.start));
  const middle = (view.start + view.end) / 2;
  const start = Math.min(domain.end - span, Math.max(domain.start, middle - span / 2));

  return { start, end: start + span };
};
