// ! How tall a long list stands: `BOX` (a list among other modules) in a scroll box of its own as
// tall as its first `LIST_BOX_ROWS` rows, the page never growing with it; `WHOLE` (the only module
// of its page, nothing below it) at its full height, scrolled with the page. Either way only the
// rows near the view are drawn.
export enum ListSize {
  BOX = "BOX",
  WHOLE = "WHOLE",
}

export const LIST_BOX_ROWS = 15;

// ! How far past the view rows are still drawn, so a quick scroll never shows an empty gap.
export const VIRTUAL_OVERSCAN_PX = 800;

// ! What a boxed list leaves of its page's view, below it once in full view: a drag held near the
// box's bottom edge scrolls the box, never the page under it.
export const LIST_BOX_MARGIN_PX = 64;
