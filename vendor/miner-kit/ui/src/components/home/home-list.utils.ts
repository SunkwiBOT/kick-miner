import {
  HOME_ACCOUNT_MAX_REM,
  HOME_ACCOUNT_MIN_REM,
  HomeColumnVar,
  HomeListPart,
} from "./home.constants";

type NeedsType = { account: number; drop: number; points: number };

const partWidth = (grid: Element, part: HomeListPart): number =>
  grid.querySelector(`[${part}]`)?.getBoundingClientRect().width ?? 0;

// ! What each column's widest cell takes whole, every row laid at its content's width for one
// synchronous read (never painted).
const measure = (list: HTMLElement): NeedsType => {
  list.toggleAttribute(HomeListPart.MEASURE, true);

  const needs = [...list.querySelectorAll(`[${HomeListPart.GRID}]`)].reduce<NeedsType>(
    (most, grid) => ({
      account: Math.max(most.account, partWidth(grid, HomeListPart.ACCOUNT)),
      drop: Math.max(most.drop, partWidth(grid, HomeListPart.DROP)),
      points: Math.max(most.points, partWidth(grid, HomeListPart.POINTS)),
    }),
    { account: 0, drop: 0, points: 0 },
  );

  list.toggleAttribute(HomeListPart.MEASURE, false);

  return needs;
};

// ! Each row is its own grid (a row lifted by a drag keeps its layout, its widths with it), so the
// list gives them all the same columns: the account column as wide as its widest heading (within
// its bounds), the points column as wide as its widest cell, the Drop the rest. Short of room, the
// Drop and the points share it evenly, a column needing less than half keeping only its need.
export const fitHomeColumns = (list: HTMLElement): (() => void) => {
  let needs: NeedsType = { account: 0, drop: 0, points: 0 };

  const fit = (): void => {
    const grids = [...list.querySelectorAll<HTMLElement>(`[${HomeListPart.GRID}]`)];
    const rem = parseFloat(getComputedStyle(document.documentElement).fontSize);
    const account = Math.min(
      HOME_ACCOUNT_MAX_REM * rem,
      Math.max(HOME_ACCOUNT_MIN_REM * rem, Math.ceil(needs.account)),
    );

    grids.forEach((grid) => grid.style.setProperty(HomeColumnVar.ACCOUNT, `${account}px`));

    const farming = grids.find((grid) => grid.querySelector(`[${HomeListPart.POINTS}]`));

    if (!farming) {
      return;
    }

    const room = partWidth(farming, HomeListPart.DROP) + partWidth(farming, HomeListPart.POINTS);
    const points = Math.floor(
      Math.min(Math.ceil(needs.points), Math.max(room / 2, room - needs.drop)),
    );

    grids.forEach((grid) => grid.style.setProperty(HomeColumnVar.POINTS, `${points}px`));
  };

  const refit = (): void => {
    needs = measure(list);
    fit();
  };

  const resized = new ResizeObserver(fit);
  const changed = new MutationObserver(refit);

  resized.observe(list);
  changed.observe(list, { childList: true, characterData: true, subtree: true });
  void document.fonts.ready.then(refit);
  refit();

  return () => {
    resized.disconnect();
    changed.disconnect();
  };
};
