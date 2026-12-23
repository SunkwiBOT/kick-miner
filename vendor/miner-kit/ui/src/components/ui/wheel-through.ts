import type { Attachment } from "svelte/attachments";

import { SCROLLING } from "./virtual-list.utils";

// ! A wheel notch told in lines (Firefox) or pages, in px.
const LINE_PX = 40;

const scrollsOn = (box: Element, by: number): boolean =>
  SCROLLING[getComputedStyle(box).overflowY] === true &&
  (by < 0 ? box.scrollTop > 0 : box.scrollTop < box.scrollHeight - box.clientHeight - 1);

const scrollerFrom = (from: Element | null, by: number, end: Element | null): Element | null => {
  for (let box = from; box && box !== end; box = box.parentElement) {
    if (scrollsOn(box, by)) {
      return box;
    }
  }

  return null;
};

// ! The wheel over a bubble or a menu standing over the page, with nothing of its own left to
// scroll that way, scrolls what stands behind it: it hangs from the body, whose own scroll the
// browser would look for, and the page would seem stuck.
export const wheelThrough: Attachment<HTMLElement> = (node) => {
  const wheeled = (event: WheelEvent): void => {
    const by = event.deltaY;

    if (
      by === 0 ||
      event.ctrlKey ||
      event.defaultPrevented ||
      !(event.target instanceof Element) ||
      scrollerFrom(event.target, by, node.parentElement)
    ) {
      return;
    }

    const behind = document
      .elementsFromPoint(event.clientX, event.clientY)
      .find((box) => !node.contains(box) && !box.contains(node));
    const scroller = scrollerFrom(behind ?? null, by, null);

    if (scroller) {
      const unit =
        event.deltaMode === WheelEvent.DOM_DELTA_PIXEL
          ? 1
          : event.deltaMode === WheelEvent.DOM_DELTA_LINE
            ? LINE_PX
            : scroller.clientHeight;

      scroller.scrollBy({ top: by * unit });
    }
  };

  node.addEventListener("wheel", wheeled, { passive: true });

  return () => node.removeEventListener("wheel", wheeled);
};
