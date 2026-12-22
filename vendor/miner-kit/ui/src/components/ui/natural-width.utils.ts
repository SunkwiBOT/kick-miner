type MeasureType = { lines: HTMLElement[]; read: () => () => void };

const waiting = new Set<MeasureType>();

const flush = (): void => {
  const batch = [...waiting];

  waiting.clear();

  const lines = batch.flatMap((entry) => entry.lines);
  const widths = lines.map((line) => line.style.width);

  for (const line of lines) {
    line.style.width = "max-content";
  }

  const reports = batch.map((entry) => entry.read());

  lines.forEach((line, index) => {
    line.style.width = widths[index];
  });

  for (const report of reports) {
    report();
  }
};

export const measureNatural = (lines: HTMLElement[], read: () => () => void): (() => void) => {
  const entry = { lines, read };

  if (waiting.size === 0) {
    queueMicrotask(flush);
  }

  waiting.add(entry);

  return () => {
    waiting.delete(entry);
  };
};
