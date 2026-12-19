import { tick } from "svelte";
import type { Attachment } from "svelte/attachments";
import { SvelteMap } from "svelte/reactivity";

import { LIST_BOX_MARGIN_PX, ListSize } from "./virtual-list.constants";
import {
  boxHeight,
  rowLayout,
  scrollParent,
  type VirtualRangeType,
  type VirtualSpanType,
  type VirtualViewType,
  visibleRows,
} from "./virtual-list.utils";

// ! `key`: what a drawn row's measured height is kept under, so a reordered row keeps its own.
// `find`: an item's index by its key, or -1.
type ListWindowSourceType = {
  count: () => number;
  columns: () => number;
  key: (row: number) => string;
  find: (key: string) => number;
  size: () => ListSize;
  estimate: () => number;
  gap: () => number;
};

const windows = new Set<ListWindow>();

// ! A row asked for from elsewhere (a link to it): the list holding it scrolls it into view, its
// own box or the page. False when no list on screen holds it.
export const revealRow = (key: string): boolean => {
  for (const list of windows) {
    const index = list.indexOf(key);

    if (index >= 0) {
      void list.reveal(index);

      return true;
    }
  }

  return false;
};

// ! The one mechanism behind every long list: it stands in its own box as tall as its first rows
// (`ListSize.BOX`, `cap`) or at its whole height (`ListSize.WHOLE`), and draws only the rows near
// the view, the others kept as room above and below them (`span.before`, `span.after`), so its
// scroll stays whole. The element it is attached to holds the drawn rows as its direct children,
// in order; boxed, that element is the box that scrolls.
export class ListWindow {
  readonly #source: ListWindowSourceType;
  #view = $state<VirtualViewType>({
    top: 0,
    height: typeof window === "undefined" ? 0 : window.innerHeight,
  });
  readonly #heights = new SvelteMap<string, number>();
  #holding = $state(false);
  #held: VirtualRangeType | null = null;
  #element: HTMLElement | undefined;
  #scroller: HTMLElement | null = null;
  // ! The page's own view, which a boxed list never outgrows: its whole box, bottom edge included,
  // fits on screen, where a drag near that edge scrolls the box.
  #room = $state(Number.POSITIVE_INFINITY);
  #page: HTMLElement | null = null;
  #frame = 0;

  readonly rows = $derived.by(() => Math.ceil(this.#source.count() / this.#source.columns()));

  // ! A row never drawn yet counts as the rows already measured, on average.
  readonly #estimate = $derived.by(() => {
    if (this.#heights.size === 0) {
      return this.#source.estimate();
    }

    let sum = 0;

    for (const height of this.#heights.values()) {
      sum += height;
    }

    return sum / this.#heights.size;
  });

  readonly #heightOf = (row: number): number | undefined =>
    this.#heights.get(this.#source.key(row));

  // ! The box's height, in px; none for a list at its whole height.
  readonly cap = $derived.by(() =>
    this.#source.size() === ListSize.BOX
      ? Math.min(
          boxHeight(
            this.rows,
            this.#source.columns(),
            this.#heightOf,
            this.#estimate,
            this.#source.gap(),
          ),
          this.#room,
        )
      : null,
  );

  // ! While held (a drag), rows once drawn stay drawn: the drag's library keeps their places.
  readonly span: VirtualSpanType = $derived.by(() => {
    const span = visibleRows(
      this.rows,
      this.#heightOf,
      this.#estimate,
      this.#source.gap(),
      this.#view,
      this.#holding ? this.#held : null,
    );

    this.#held = this.#holding ? { start: span.start, end: span.end } : null;

    return span;
  });

  constructor(source: ListWindowSourceType) {
    this.#source = source;
  }

  indexOf(key: string): number {
    return this.#source.find(key);
  }

  hold(on: boolean): void {
    this.#holding = on;
    this.#schedule();
  }

  // ! The measured heights no longer apply (a grid regrouped in other columns).
  forget(): void {
    this.#heights.clear();
  }

  // ! Scrolls the item at `index` into the middle of the view unless it shows whole there; once
  // this resolves its row is drawn. Its place comes from the rows' layout, never from the page,
  // where a row still sliding to its new place (`animate:flip`) is not yet.
  async reveal(index: number): Promise<void> {
    const row = Math.floor(index / this.#source.columns());
    const scroller = this.#scroller ?? document.scrollingElement;

    if (index < 0 || row >= this.rows || !scroller) {
      return;
    }

    this.#follow();

    const { tops } = rowLayout(row + 1, this.#heightOf, this.#estimate, this.#source.gap());
    const top = tops[row];
    const bottom = top + (this.#heightOf(row) ?? this.#estimate);
    const view = this.#view;

    if (top >= view.top && bottom <= view.top + view.height) {
      return;
    }

    scroller.scrollTop += (top + bottom) / 2 - (view.top + view.height / 2);

    if (this.#page) {
      scroller.scrollIntoView({ block: "nearest" });
    }

    this.#follow();
    await tick();
  }

  #schedule(): void {
    if (this.#frame === 0 && typeof requestAnimationFrame !== "undefined") {
      this.#frame = requestAnimationFrame(() => {
        this.#frame = 0;
        this.#follow();
      });
    }
  }

  #follow(): void {
    const element = this.#element;

    if (!element) {
      return;
    }

    const scroller = this.#scroller;

    if (this.#source.size() === ListSize.BOX && scroller) {
      this.#room = (this.#page?.clientHeight ?? window.innerHeight) - LIST_BOX_MARGIN_PX;
    }

    const top = scroller ? scroller.getBoundingClientRect().top + scroller.clientTop : 0;

    this.#view = {
      top: top - element.getBoundingClientRect().top - element.clientTop,
      height: scroller ? scroller.clientHeight : window.innerHeight,
    };
  }

  // ! The element holding the rows: its nearest scrolling ancestor (its box, else the page's
  // scroller, else the window) moves the view, its children's sizes are measured.
  readonly attach: Attachment<HTMLElement> = (element) => {
    this.#element = element;
    this.#scroller = scrollParent(element);
    this.#page =
      this.#source.size() === ListSize.BOX && this.#scroller ? scrollParent(this.#scroller) : null;

    const target: HTMLElement | Window = this.#scroller ?? window;
    const scrolled = (): void => this.#schedule();
    const resized = new ResizeObserver(scrolled);
    const measured = new ResizeObserver((entries) => {
      const first = this.span.start;

      for (const entry of entries) {
        const index = Array.prototype.indexOf.call(element.children, entry.target);
        const height = entry.borderBoxSize[0]?.blockSize ?? entry.contentRect.height;

        if (index < 0 || height <= 0) {
          continue;
        }

        const key = this.#source.key(first + index);

        if (this.#heights.get(key) !== height) {
          this.#heights.set(key, height);
        }
      }
    });

    $effect(() => {
      measured.disconnect();

      if (this.span.end > this.span.start) {
        for (const child of element.children) {
          measured.observe(child);
        }
      }
    });

    windows.add(this);
    target.addEventListener("scroll", scrolled, { passive: true });
    resized.observe(this.#scroller ?? document.documentElement);
    resized.observe(element);

    if (this.#page) {
      resized.observe(this.#page);
    }

    this.#follow();

    return () => {
      windows.delete(this);
      target.removeEventListener("scroll", scrolled);
      resized.disconnect();
      measured.disconnect();
      cancelAnimationFrame(this.#frame);
      this.#frame = 0;
      this.#element = undefined;
    };
  };
}
