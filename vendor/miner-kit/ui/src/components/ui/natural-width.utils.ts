type MeasureType = { lines: HTMLElement[]; read: (widths: number[]) => () => void };

const waiting = new Set<MeasureType>();

// ! A wrapping line's width on one line, read from the layout as it is: what stands on it, gaps
// included. Null when something on it fills the line, cut to its room.
const oneLine = (line: HTMLElement): number | null => {
  const gap = parseFloat(getComputedStyle(line).columnGap) || 0;
  let width = -gap;

  for (const child of line.children) {
    const own = child.getBoundingClientRect().width;

    if (own >= line.clientWidth - 1) {
      return null;
    }

    width += own + gap;
  }

  return Math.round(Math.max(0, width));
};

const flush = (): void => {
  const batch = [...waiting];

  waiting.clear();

  const natural = new Map(
    batch.flatMap(({ lines }) => lines.map((line) => [line, oneLine(line)] as const)),
  );
  const cut = [...natural].filter(([, width]) => width === null).map(([line]) => line);
  const widths = cut.map((line) => line.style.width);

  for (const line of cut) {
    line.style.width = "max-content";
  }

  for (const line of cut) {
    natural.set(line, line.offsetWidth);
  }

  cut.forEach((line, index) => {
    line.style.width = widths[index];
  });

  const reports = batch.map(({ lines, read }) => read(lines.map((line) => natural.get(line) ?? 0)));

  for (const report of reports) {
    report();
  }
};

// ! The natural widths of wrapping flex lines, read for every row at once.
export const measureNatural = (
  lines: HTMLElement[],
  read: (widths: number[]) => () => void,
): (() => void) => {
  const entry = { lines, read };

  if (waiting.size === 0) {
    queueMicrotask(flush);
  }

  waiting.add(entry);

  return () => {
    waiting.delete(entry);
  };
};
