// ! A scroll tells every frame it moves in: it has ended once a whole frame passed without a word,
// and this long at least. The time alone would end it between two slow frames.
export const SCROLL_IDLE_MS = 150;

let active = false;
let scrolledAt = 0;
let frames = 0;

const settle = (): void => {
  frames += 1;

  if (frames > 1 && performance.now() - scrolledAt > SCROLL_IDLE_MS) {
    active = false;
  } else {
    requestAnimationFrame(settle);
  }
};

// ! An element's scroll does not bubble: only the capture phase sees it.
window.addEventListener(
  "scroll",
  (event) => {
    scrolledAt = event.timeStamp;
    frames = 0;

    if (!active) {
      active = true;
      requestAnimationFrame(settle);
    }
  },
  { capture: true, passive: true },
);

export const scrolling = (): boolean => active;
