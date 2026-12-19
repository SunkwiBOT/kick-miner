// ! The glyphs a shown icon stands over beside its link fade out under it (`::highlight()`, links.css); a
// picture there fades out from its edge on the link's side, as deep as the attribute's property (in px).
export const LINK_ICON_UNDER_HIGHLIGHT = "link-icon-under";
export const LINK_ICON_UNDER_ATTRIBUTE = "data-link-icon-under";
export const LINK_ICON_UNDER_PROPERTY = "--link-icon-under";

const PICTURE_SELECTOR = "img, svg, [data-picture]";

const crosses = (first: DOMRect, second: DOMRect): boolean =>
  first.left < second.right &&
  first.right > second.left &&
  first.top < second.bottom &&
  first.bottom > second.top;

// ! Whether the icon beside the name, 1 px off its holder (the empty box at its first or last glyph), would be
// cut by a box clipping its horizontal overflow (an inline box's overflow does not apply).
export const linkIconClipped = (
  holder: HTMLElement,
  icon: HTMLElement,
  before: boolean,
): boolean => {
  const anchor = holder.getBoundingClientRect().left;
  const left = before ? anchor - 1 - icon.offsetWidth : anchor + 1;
  const right = left + icon.offsetWidth;

  for (let box = holder.parentElement; box; box = box.parentElement) {
    const style = getComputedStyle(box);

    if (
      style.overflowX === "visible" ||
      style.display === "inline" ||
      style.display === "contents"
    ) {
      continue;
    }

    const start = box.getBoundingClientRect().left + box.clientLeft;

    if (left < start || right > start + box.clientWidth) {
      return true;
    }
  }

  return false;
};

// ! The glyphs beside the name on the icon's side, in the page's order (after its last glyph, before its first
// for an icon before it), that the shown icon stands over: a sentence's next word, its full stop, a badge's
// label. Read up to the first glyph off its line (the next line's, the previous one's for an icon before it).
const glyphsUnder = (name: HTMLElement, icon: DOMRect, before: boolean): Range[] => {
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  const glyphs: Range[] = [];

  walker.currentNode = name;

  for (
    let node = before ? walker.previousNode() : walker.nextNode();
    node;
    node = before ? walker.previousNode() : walker.nextNode()
  ) {
    const whole = document.createRange();

    whole.selectNodeContents(node);

    if (name.contains(node) || whole.getClientRects().length === 0) {
      continue;
    }

    const length = whole.endOffset;

    for (let step = 0; step < length; step += 1) {
      const index = before ? length - 1 - step : step;
      const glyph = document.createRange();

      glyph.setStart(node, index);
      glyph.setEnd(node, index + 1);

      const rects = [...glyph.getClientRects()];
      // ! A collapsed blank draws no box.
      const rect = rects.at(0);

      if (rect && (before ? rect.bottom <= icon.top : rect.top >= icon.bottom)) {
        return glyphs;
      }

      if (rects.some((part) => crosses(part, icon))) {
        glyphs.push(glyph);
      }
    }
  }

  return glyphs;
};

// ! What the shown icon stands over beside the name besides text, hit-tested along its middle: a picture (a
// logo after a name), and a box whose `::before` draws a glyph at its start under it (the « · » of the next
// `Part`). Never the name, the icon, nor a box holding them.
const boxesUnder = (name: HTMLElement, shown: HTMLElement, icon: DOMRect): Element[] => {
  const boxes = new Set<Element>();
  const middle = (icon.top + icon.bottom) / 2;

  for (const x of [icon.left + 1, (icon.left + icon.right) / 2, icon.right - 1]) {
    for (const box of document.elementsFromPoint(x, middle)) {
      if (box.contains(name) || name.contains(box) || shown.contains(box)) {
        continue;
      }

      const { content, width } = getComputedStyle(box, "::before");
      const { left, top, bottom } = box.getBoundingClientRect();
      const separator =
        content !== "none" &&
        content !== "normal" &&
        crosses(new DOMRect(left, top, Number.parseFloat(width) || 0, bottom - top), icon);

      if (box.matches(PICTURE_SELECTOR) || separator) {
        boxes.add(box);
      }
    }
  }

  return [...boxes];
};

export type LinkIconUnderType = { glyphs: Range[]; boxes: Element[] };

// ! Fades out what the shown icon stands over beside the name; `showLinkIconUnder` shows it again.
export const fadeLinkIconUnder = (
  name: HTMLElement,
  shown: HTMLElement,
  before: boolean,
): LinkIconUnderType => {
  const icon = shown.getBoundingClientRect();
  const glyphs = glyphsUnder(name, icon, before);
  const boxes = boxesUnder(name, shown, icon);
  let highlight = CSS.highlights.get(LINK_ICON_UNDER_HIGHLIGHT);

  if (!highlight) {
    highlight = new Highlight();
    CSS.highlights.set(LINK_ICON_UNDER_HIGHLIGHT, highlight);
  }

  for (const glyph of glyphs) {
    highlight.add(glyph);
  }

  for (const box of boxes) {
    const { left, right } = box.getBoundingClientRect();

    box.setAttribute(
      LINK_ICON_UNDER_ATTRIBUTE,
      box.matches(PICTURE_SELECTOR) ? (before ? "start" : "end") : "before",
    );
    (box as HTMLElement).style.setProperty(
      LINK_ICON_UNDER_PROPERTY,
      `${before ? right - icon.left : icon.right - left}px`,
    );
  }

  return { glyphs, boxes };
};

export const showLinkIconUnder = ({ glyphs, boxes }: LinkIconUnderType): void => {
  const highlight = CSS.highlights.get(LINK_ICON_UNDER_HIGHLIGHT);

  for (const glyph of glyphs) {
    highlight?.delete(glyph);
  }

  for (const box of boxes) {
    box.removeAttribute(LINK_ICON_UNDER_ATTRIBUTE);
    (box as HTMLElement).style.removeProperty(LINK_ICON_UNDER_PROPERTY);
  }
};
