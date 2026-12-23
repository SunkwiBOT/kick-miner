type TipAnchorType = {
  anchor: HTMLElement | { getBoundingClientRect: () => DOMRect } | null;
  side: "top" | "right" | "bottom" | "left";
};

const SIDES = ["top", "right", "bottom", "left"] as const;

// ! A tip opened from inside a bubble hangs from the bubble and what opened it, taken together: it
// covers neither.
export const tipAnchor = (trigger: HTMLElement | null): TipAnchorType => {
  const bubble = trigger?.closest<HTMLElement>("[data-slot=popover-content]");

  if (!bubble) {
    return { anchor: trigger, side: "top" };
  }

  const opener = document.querySelector(`[aria-controls="${CSS.escape(bubble.id)}"]`);

  return {
    anchor: {
      getBoundingClientRect: () => {
        const rects = [bubble, opener].flatMap((el) => (el ? [el.getBoundingClientRect()] : []));
        const left = Math.min(...rects.map((rect) => rect.left));
        const top = Math.min(...rects.map((rect) => rect.top));

        return new DOMRect(
          left,
          top,
          Math.max(...rects.map((rect) => rect.right)) - left,
          Math.max(...rects.map((rect) => rect.bottom)) - top,
        );
      },
    },
    side: SIDES.find((side) => side === bubble.dataset.side) ?? "bottom",
  };
};
