// ! An invented demo account's picture, drawn here from its name: a mirrored 5×5 pattern on a
// muted ground of one hue, as an inline SVG (`data:`), never a remote picture.
const GRID = 5;
const HALF = Math.ceil(GRID / 2);
const HUES = 360;

// ! FNV-1a: the same name always draws the same picture.
const hashName = (name: string): number => {
  let hash = 0x811c9dc5;

  for (const char of name) {
    hash = Math.imul(hash ^ (char.codePointAt(0) ?? 0), 0x01000193);
  }

  return hash >>> 0;
};

export const demoAvatar = (name: string): string => {
  const hash = hashName(name);
  const hue = (hash >>> (GRID * HALF)) % HUES;
  const cells: string[] = [];

  for (let row = 0; row < GRID; row += 1) {
    for (let column = 0; column < HALF; column += 1) {
      if ((hash >>> (row * HALF + column)) & 1) {
        cells.push(`<rect x="${column}" y="${row}" width="1" height="1"/>`);

        if (column !== GRID - 1 - column) {
          cells.push(`<rect x="${GRID - 1 - column}" y="${row}" width="1" height="1"/>`);
        }
      }
    }
  }

  const svg =
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="-1 -1 ${GRID + 2} ${GRID + 2}" shape-rendering="crispEdges">` +
    `<rect x="-1" y="-1" width="${GRID + 2}" height="${GRID + 2}" fill="hsl(${hue}, 18%, 24%)"/>` +
    `<g fill="hsl(${hue}, 52%, 64%)">${cells.join("")}</g></svg>`;

  return `data:image/svg+xml,${encodeURIComponent(svg)}`;
};
