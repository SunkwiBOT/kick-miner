// ! The container width from which a side column stands beside the page's main column: the same
// breakpoint as the grid that puts it there, so a column stacked under the main one is never sticky.
export enum StickyFrom {
  W4XL = "W4XL",
  W5XL = "W5XL",
  W7XL = "W7XL",
}

// ! Sticky only beside the main column, never taller than the page's view (`--sticky-room`), its own
// scroll taking the rest, so its end is always reachable; its stacked modules keep their height and
// scroll with it.
export const STICKY_COLUMN_CLASSES: Record<StickyFrom, string> = {
  [StickyFrom.W4XL]: "@4xl:sticky @4xl:top-0 @4xl:max-h-(--sticky-room) @4xl:*:shrink-0",
  [StickyFrom.W5XL]: "@5xl:sticky @5xl:top-0 @5xl:max-h-(--sticky-room) @5xl:*:shrink-0",
  [StickyFrom.W7XL]: "@7xl:sticky @7xl:top-0 @7xl:max-h-(--sticky-room) @7xl:*:shrink-0",
};

// ! A column whose own list scrolls inside it takes the whole room, the list filling what is left.
export const STICKY_COLUMN_FILL_CLASSES: Record<StickyFrom, string> = {
  [StickyFrom.W4XL]: "@4xl:h-(--sticky-room)",
  [StickyFrom.W5XL]: "@5xl:h-(--sticky-room)",
  [StickyFrom.W7XL]: "@7xl:h-(--sticky-room)",
};
