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

// ! The rows to draw (`start` to `end`, excluded) and the room kept above and below them, the view
// relative to the list's own top. `keep`: rows that stay drawn whatever the view (a drag's).
export const visibleRows = (
  rows: number,
  heightOf: (row: number) => number | undefined,
  estimate: number,
  gap: number,
  view: VirtualViewType,
  keep: VirtualRangeType | null = null,
): VirtualSpanType => {
  const { tops, total } = rowLayout(rows, heightOf, estimate, gap);
  const bottom = (row: number): number => tops[row] + (heightOf(row) ?? estimate);
  const from = view.top - VIRTUAL_OVERSCAN_PX;
  const to = view.top + view.height + VIRTUAL_OVERSCAN_PX;
  const found = tops.findIndex((_, row) => bottom(row) >= from);
  const first = found === -1 ? Math.max(0, rows - 1) : found;
  const past = tops.findIndex((top, row) => row > first && top > to);
  const last = past === -1 ? rows : past;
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
