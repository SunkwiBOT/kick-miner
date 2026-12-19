import type { Attachment } from "svelte/attachments";
import { EDGE_FADE_PX } from "./ui.constants";
import { SCROLLING } from "./virtual-list.utils";

type EdgesType = { top: number; right: number; bottom: number; left: number };

type AxesType = { x: boolean; y: boolean };

const SOLID = "linear-gradient(#000, #000)";

const fadeTo = (direction: string, start: number, end: number): string =>
  `linear-gradient(to ${direction}, transparent, #000 ${start}px, #000 calc(100% - ${end}px), transparent)`;

// ! Each edge fades over the distance left to scroll past it, up to the full width: the fade
// grows in as the content moves and is gone at either end, so the first and last rows read whole.
// An axis the box clips without scrolling (`overflow-y-hidden` on a sideways strip) never fades.
const hiddenEdges = (node: HTMLElement, axes: AxesType): EdgesType => {
  const fade = (distance: number): number =>
    distance < 1 ? 0 : Math.min(Math.round(distance), EDGE_FADE_PX);

  return {
    top: axes.y ? fade(node.scrollTop) : 0,
    right: axes.x ? fade(node.scrollWidth - node.clientWidth - node.scrollLeft) : 0,
    bottom: axes.y ? fade(node.scrollHeight - node.clientHeight - node.scrollTop) : 0,
    left: axes.x ? fade(node.scrollLeft) : 0,
  };
};

const scrollAxes = (node: HTMLElement): AxesType => {
  const style = getComputedStyle(node);

  return { x: SCROLLING[style.overflowX] === true, y: SCROLLING[style.overflowY] === true };
};

// ! The borders and the scrollbars around the scrolled content: a mask covers the whole box, so
// they get a solid layer each, the gradients only the content between them.
const frameEdges = (node: HTMLElement): EdgesType => {
  const style = getComputedStyle(node);
  const top = parseFloat(style.borderTopWidth);
  const left = parseFloat(style.borderLeftWidth);

  return {
    top,
    right: node.offsetWidth - node.clientWidth - left,
    bottom: node.offsetHeight - node.clientHeight - top,
    left,
  };
};

const applyFrame = (node: HTMLElement, frame: EdgesType): void => {
  const inner = `calc(100% - ${frame.left + frame.right}px) calc(100% - ${frame.top + frame.bottom}px)`;
  const origin = `${frame.left}px ${frame.top}px`;

  node.style.maskSize = `100% ${frame.top}px, 100% ${frame.bottom}px, ${frame.left}px 100%, ${frame.right}px 100%, ${inner}, ${inner}`;
  node.style.maskPosition = `0 0, 0 100%, 0 0, 100% 0, ${origin}, ${origin}`;
  node.style.maskRepeat = "no-repeat";
  node.style.maskComposite = "add, add, add, add, intersect, add";
};

const clearMask = (node: HTMLElement): void => {
  for (const property of [
    "mask-image",
    "mask-size",
    "mask-position",
    "mask-repeat",
    "mask-composite",
  ]) {
    node.style.removeProperty(property);
  }
};

// ! A scroll box fades its content out at each edge where more of it hides, as a mask so it
// suits every theme and surface, never over its borders or scrollbars. It follows the scroll,
// the box's size and its content's. Its scroll padding keeps a row reached by the keyboard or
// `scrollIntoView` clear of the fade.
// ! `overscroll-behavior: contain` keeps a bounded list's own scroll from chaining into the
// page once it is moving, but a list with nothing of its own to scroll (fewer rows than its
// max height, or none yet) still claims both of its boundaries under that rule: the wheel
// never reaches the real scroll container behind it. Contain is applied only once the box
// truly overflows, so an empty or short list always lets the wheel through to whatever
// scrolls next (the dialog body, the page).
export const overscrollWhenScrollable: Attachment<HTMLElement> = (node) => {
  let axes = scrollAxes(node);

  const update = (): void => {
    const overflows =
      (axes.y && node.scrollHeight > node.clientHeight) ||
      (axes.x && node.scrollWidth > node.clientWidth);

    node.style.overscrollBehavior = overflows ? "contain" : "auto";
  };

  const resize = (): void => {
    axes = scrollAxes(node);
    update();
  };

  const sizes = new ResizeObserver(resize);
  const children = new MutationObserver(update);

  sizes.observe(node);
  children.observe(node, { childList: true });
  update();

  return () => {
    sizes.disconnect();
    children.disconnect();
    node.style.removeProperty("overscroll-behavior");
  };
};

export const edgeFade: Attachment<HTMLElement> = (node) => {
  let shown = "";
  let framed = "";
  let axes = scrollAxes(node);

  node.style.scrollPadding = `${EDGE_FADE_PX}px`;

  const update = (): void => {
    const edges = hiddenEdges(node, axes);
    const key = `${edges.top} ${edges.right} ${edges.bottom} ${edges.left}`;

    if (key === shown) {
      return;
    }

    shown = key;

    if (!edges.top && !edges.right && !edges.bottom && !edges.left) {
      clearMask(node);
      framed = "";

      return;
    }

    if (!framed) {
      const frame = frameEdges(node);

      framed = `${frame.top} ${frame.right} ${frame.bottom} ${frame.left}`;
      applyFrame(node, frame);
    }

    node.style.maskImage = `${SOLID}, ${SOLID}, ${SOLID}, ${SOLID}, ${fadeTo("bottom", edges.top, edges.bottom)}, ${fadeTo("right", edges.left, edges.right)}`;
  };

  const resize = (): void => {
    axes = scrollAxes(node);

    if (framed) {
      const frame = frameEdges(node);
      const key = `${frame.top} ${frame.right} ${frame.bottom} ${frame.left}`;

      if (key !== framed) {
        framed = key;
        applyFrame(node, frame);
      }
    }

    update();
  };

  const sizes = new ResizeObserver(resize);
  const observeChildren = (): void => {
    for (const child of node.children) {
      sizes.observe(child);
    }
  };
  const children = new MutationObserver(() => {
    observeChildren();
    update();
  });

  sizes.observe(node);
  observeChildren();
  children.observe(node, { childList: true });
  node.addEventListener("scroll", update, { passive: true });

  return () => {
    sizes.disconnect();
    children.disconnect();
    node.removeEventListener("scroll", update);
    node.style.removeProperty("scroll-padding");
    clearMask(node);
  };
};
