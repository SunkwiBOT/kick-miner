// ! A box that clips its own text (an ellipsis, a line clamp, hidden overflow) and holds more than it shows
// on the side it clips, the trigger itself or any box inside it.
export const isCut = (root: HTMLElement): boolean =>
  [root, ...root.querySelectorAll<HTMLElement>("*")].some((box) => {
    const style = getComputedStyle(box);
    const across = style.overflowX !== "visible" || style.textOverflow === "ellipsis";
    const down = style.overflowY !== "visible" || style.webkitLineClamp !== "none";

    return (
      (across && box.scrollWidth > box.clientWidth + 1) ||
      (down && box.scrollHeight > box.clientHeight + 1)
    );
  });
