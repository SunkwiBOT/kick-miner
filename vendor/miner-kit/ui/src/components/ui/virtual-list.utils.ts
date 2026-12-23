import { LIST_BOX_ROWS, VIRTUAL_OVERSCAN_PX } from "./virtual-list.constants";

export type VirtualViewType = { top: number; height: number };

export type VirtualRangeType = { start: number; end: number };

export type VirtualSpanType = VirtualRangeType & { before: number; after: number; total: number };

export type RowLayoutType = { tops: number[]; total: number };

// ! Each row's top and the height the rows take together, from the measured heights (the estimate
// for a row not drawn yet), rows `gap` px apart.
export const rowLayout = (
  rows: number,
  heightOf: (row: number) => number | undefined,
  estimate: number,
  gap: number,
): RowLayoutType => {
  const tops: number[] = [];
  let offset = 0;

  for (let row = 0; row < rows; row += 1) {
    tops.push(offset);
    offset += (heightOf(row) ?? estimate) + gap;
  }

  return { tops, total: Math.max(0, offset - gap) };
};

export type LaidRowsType = { keys: string[]; tops: number[] };

// ! How far the rows being read moved between two layouts, in px: the first row whole below `top`
// (the view's own top, in the list), the last one where none is, or the row `held`. 0 when the rows
// themselves were reordered: the reader moved one, and follows it.
export const readingShift = (
  before: LaidRowsType,
  after: LaidRowsType,
  top: number,
  held: number | null,
): number => {
  const places = new Map(after.keys.map((key, row) => [key, row]));
  const kept = before.keys.flatMap((key, row) => {
    const place = places.get(key);

    return place === undefined ? [] : [{ row, place }];
  });

  if (kept.some(({ place }, index) => index > 0 && place < kept[index - 1].place)) {
    return 0;
  }

  const read =
    held === null
      ? (kept.find(({ row }) => before.tops[row] >= top) ?? kept.at(-1))
      : kept.find(({ row }) => row === held);

  return read ? after.tops[read.place] - before.tops[read.row] : 0;
};

// ! The rows (`start` to `end`, excluded) standing between two heights of the list.
export const rowsBetween = (
  rows: number,
  { tops }: RowLayoutType,
  heightOf: (row: number) => number,
  from: number,
  to: number,
): VirtualRangeType => {
  const found = tops.findIndex((top, row) => top + heightOf(row) >= from);
  const start = found === -1 ? Math.max(0, rows - 1) : found;
  const past = tops.findIndex((top, row) => row > start && top > to);

  return { start, end: past === -1 ? rows : past };
};

// ! The rows one more frame draws on the way from `drawn` to `wanted`, `by` more at most: those in
// view (`seen`) first, then the ones past it, the shorter side first.
export const nextRows = (
  drawn: VirtualRangeType,
  wanted: VirtualRangeType,
  seen: VirtualRangeType,
  by: number,
): VirtualRangeType => {
  let start = Math.max(drawn.start, wanted.start);
  let end = Math.min(drawn.end, wanted.end);

  // ! Rows still drawn away from the view would have the gap between filled first.
  if (start >= end || start > seen.end || end < seen.start) {
    start = Math.min(Math.max(seen.start, wanted.start), wanted.end);
    end = start;
  }

  for (let left = by; left > 0 && (start > wanted.start || end < wanted.end); left -= 1) {
    const below = end < wanted.end;
    const above = start > wanted.start;

    if (
      below &&
      (end < seen.end || !above || (start <= seen.start && end - seen.end <= seen.start - start))
    ) {
      end += 1;
    } else {
      start -= 1;
    }
  }

  return { start, end };
};

// ! The rows to draw (`start` to `end`, excluded) and the room kept above and below them, the view
// relative to the list's own top. `keep`: rows that stay drawn whatever the view (a drag's).
// `limit`: the only rows drawn yet (`nextRows`).
export const visibleRows = (
  rows: number,
  heightOf: (row: number) => number | undefined,
  estimate: number,
  gap: number,
  view: VirtualViewType,
  keep: VirtualRangeType | null = null,
  limit: VirtualRangeType | null = null,
): VirtualSpanType => {
  const layout = rowLayout(rows, heightOf, estimate, gap);
  const { tops, total } = layout;
  const near = rowsBetween(
    rows,
    layout,
    (row) => heightOf(row) ?? estimate,
    view.top - VIRTUAL_OVERSCAN_PX,
    view.top + view.height + VIRTUAL_OVERSCAN_PX,
  );
  const first = limit ? Math.min(Math.max(near.start, limit.start), near.end) : near.start;
  const last = limit ? Math.max(first, Math.min(near.end, limit.end)) : near.end;
  const start = Math.min(first, keep?.start ?? first);
  const end = Math.min(rows, Math.max(last, keep?.end ?? last));

  return {
    start,
    end,
    before: tops[start] ?? 0,
    after: end < rows ? total - (tops[end] - gap) : 0,
    total,
  };
};

// ! A boxed list's height: its first `LIST_BOX_ROWS` items of its `rows`, as many rows as they
// fill at `columns` a row.
export const boxHeight = (
  rows: number,
  columns: number,
  heightOf: (row: number) => number | undefined,
  estimate: number,
  gap: number,
): number =>
  rowLayout(Math.min(rows, Math.ceil(LIST_BOX_ROWS / columns)), heightOf, estimate, gap).total;

export const SCROLLING: Readonly<Partial<Record<string, true>>> = {
  auto: true,
  scroll: true,
  overlay: true,
};

// ! The nearest ancestor that scrolls vertically: a page's own scroller, not the window.
export const scrollParent = (element: HTMLElement): HTMLElement | null => {
  for (let node = element.parentElement; node; node = node.parentElement) {
    if (SCROLLING[getComputedStyle(node).overflowY]) {
      return node;
    }
  }

  return null;
};
