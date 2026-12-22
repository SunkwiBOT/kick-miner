import {
  HOME_ACCOUNT_MAX_REM,
  HOME_ACCOUNT_MIN_REM,
  HOME_ACCOUNT_VAR,
  HOME_GRIP_GAP_REM,
  HomeListPart,
} from "./home.constants";

const widest = (list: HTMLElement, part: HomeListPart): number =>
  Math.max(
    0,
    ...[...list.querySelectorAll(`[${part}]`)].map((part) => part.getBoundingClientRect().width),
  );

// ! Each row is its own grid (a row lifted by a drag keeps its layout), so the list gives them all
// the same account column, as wide as the widest name or farm badge: what an account is called and
// set to farm, never what it is doing, so no live text ever moves a column.
export const fitHomeColumns = (list: HTMLElement): (() => void) => {
  const fit = (): void => {
    const rem = parseFloat(getComputedStyle(document.documentElement).fontSize);
    const grip = widest(list, HomeListPart.GRIP);
    const account =
      Math.min(
        HOME_ACCOUNT_MAX_REM * rem,
        Math.max(HOME_ACCOUNT_MIN_REM * rem, Math.ceil(widest(list, HomeListPart.ACCOUNT_SIZE))),
      ) + (grip > 0 ? Math.ceil(grip) + HOME_GRIP_GAP_REM * rem : 0);

    for (const grid of list.querySelectorAll<HTMLElement>(`[${HomeListPart.GRID}]`)) {
      grid.style.setProperty(HOME_ACCOUNT_VAR, `${account}px`);
    }
  };

  const changed = new MutationObserver(fit);

  changed.observe(list, { childList: true, characterData: true, subtree: true });
  void document.fonts.ready.then(fit);
  fit();

  return () => changed.disconnect();
};
