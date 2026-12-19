import { DRAGGED_ELEMENT_ID } from "svelte-dnd-action";

// ! While a row is held on a touch screen, a second finger scrolls what is under it.
// `svelte-dnd-action` cancels every touch move of the page while it drags and drops the row on
// any lifted finger: here, in the capture phase before it, a move of two fingers or more scrolls
// the scroller under the second one, and a lifted finger with another still down never reaches
// it. Its own scrolling at the edges stays as it is.
const dragging = (): boolean => document.getElementById(DRAGGED_ELEMENT_ID) !== null;

const scrollerAt = (x: number, y: number): Element => {
  for (let node = document.elementFromPoint(x, y); node; node = node.parentElement) {
    const overflow = getComputedStyle(node).overflowY;

    if ((overflow === "auto" || overflow === "scroll") && node.scrollHeight > node.clientHeight) {
      return node;
    }
  }

  return document.scrollingElement ?? document.documentElement;
};

let users = 0;
let lastY: number | null = null;

const onMove = (event: TouchEvent): void => {
  if (event.touches.length < 2 || !dragging()) {
    lastY = null;

    return;
  }

  const second = event.touches[1];

  if (lastY !== null) {
    scrollerAt(second.clientX, second.clientY).scrollBy({ top: lastY - second.clientY });
  }

  lastY = second.clientY;
};

const onEnd = (event: TouchEvent): void => {
  lastY = null;

  if (event.touches.length > 0 && dragging()) {
    event.stopImmediatePropagation();
  }
};

// ! Every sortable zone on the page holds it; the listeners stay while one of them is there.
export const holdTwoFingerScroll = (): (() => void) => {
  users += 1;

  if (users === 1) {
    window.addEventListener("touchmove", onMove, { capture: true, passive: true });
    window.addEventListener("touchend", onEnd, { capture: true });
    window.addEventListener("touchcancel", onEnd, { capture: true });
  }

  return () => {
    users -= 1;

    if (users === 0) {
      window.removeEventListener("touchmove", onMove, { capture: true });
      window.removeEventListener("touchend", onEnd, { capture: true });
      window.removeEventListener("touchcancel", onEnd, { capture: true });
    }
  };
};
