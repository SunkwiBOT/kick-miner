import { tick, untrack } from "svelte";
import type { Attachment } from "svelte/attachments";
import { SvelteMap } from "svelte/reactivity";

import { SCROLL_IDLE_MS, scrolling } from "../../lib/state/scrolling";
import {
  ITEMS_A_FRAME,
  SLOW_FRAME_MS,
  LIST_BOX_MARGIN_PX,
  ListSize,
  VIRTUAL_OVERSCAN_PX,
} from "./virtual-list.constants";
import {
  boxHeight,
  type LaidRowsType,
  nextRows,
  readingShift,
  rowLayout,
  rowsBetween,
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

const keepers = new WeakMap<HTMLElement, ListWindow>();

// ! Under half a pixel, a layout's rounding, never a move.
const MOVED_PX = 0.5;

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
  // ! While a scroll draws its rows a few a frame, the ones drawn so far.
  #limit = $state.raw<VirtualRangeType | null>(null);
  #element: HTMLElement | undefined;
  #scroller: HTMLElement | null = null;
  // ! The page's own view, which a boxed list never outgrows: its whole box, bottom edge included,
  // fits on screen, where a drag near that edge scrolls the box.
  #room = $state(Number.POSITIVE_INFINITY);
  #page: HTMLElement | null = null;
  #frame = 0;
  // ! When the last frame that drew rows of a scroll ran.
  #steppedAt = Number.NEGATIVE_INFINITY;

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

  // ! Every row's key and top as last laid out, what the next layout is compared with.
  #laid: LaidRowsType | null = null;
  // ! Where the list starts in its page, whatever the scroll.
  #offset: number | null = null;
  // ! Each scroller's place as it last told it: rows that go may leave it past its end, and the
  // browser then brings it back before anything here runs.
  readonly #seen = new WeakMap<HTMLElement, number>();
  // ! While the list scrolls, what its scroll still owes, in px, the rows shifted by as much
  // meanwhile: writing `scrollTop` then would stop a smooth scroll short.
  #owed = 0;
  #settling: ReturnType<typeof setTimeout> | undefined;

  readonly #heightOf = (row: number): number | undefined =>
    this.#heights.get(this.#source.key(row));

  readonly #layout: LaidRowsType = $derived.by(() => ({
    keys: Array.from({ length: this.rows }, (_, row) => this.#source.key(row)),
    tops: rowLayout(this.rows, this.#heightOf, this.#estimate, this.#source.gap()).tops,
  }));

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
      this.#limit,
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
    this.#settle();
    this.#holding = on;
    this.#schedule();
  }

  // ! The measured heights no longer apply (a grid regrouped in other columns).
  forget(): void {
    this.#heights.clear();
  }

  // ! Scrolls the item at `index` into the middle of the view unless it shows whole there; once
  // this resolves its row is drawn. Its place comes from the rows' layout, never from the page,
  // where a row still sliding to its new place (`Sortable`) is not yet.
  async reveal(index: number): Promise<void> {
    const row = Math.floor(index / this.#source.columns());
    const scroller = this.#scroller ?? document.scrollingElement;

    if (index < 0 || row >= this.rows || !scroller) {
      return;
    }

    this.#settle();
    this.#follow();

    const { tops } = rowLayout(row + 1, this.#heightOf, this.#estimate, this.#source.gap());
    const top = tops[row];
    const bottom = top + (this.#heightOf(row) ?? this.#estimate);
    const view = this.#view;

    if (top >= view.top && bottom <= view.top + view.height) {
      return;
    }

    scroller.scrollTop += (top + bottom) / 2 - (view.top + view.height / 2);

    if (this.#scroller) {
      this.#seen.set(this.#scroller, this.#scroller.scrollTop);
    }

    if (this.#page) {
      scroller.scrollIntoView({ block: "nearest" });
    }

    this.#follow(true);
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

  // ! `whole`: every row near the view at once, for one asked for by name.
  #follow(whole = false): void {
    const element = this.#element;

    if (!element) {
      return;
    }

    const drawn = this.span;

    const scroller = this.#scroller;

    if (this.#source.size() === ListSize.BOX && scroller) {
      this.#room = (this.#page?.clientHeight ?? window.innerHeight) - LIST_BOX_MARGIN_PX;
    }

    const top = scroller ? scroller.getBoundingClientRect().top + scroller.clientTop : 0;

    this.#view = {
      top: top - element.getBoundingClientRect().top - element.clientTop,
      height: scroller ? scroller.clientHeight : window.innerHeight,
    };
    this.#limit = whole ? null : this.#nextLimit(drawn);
    this.#claim();
  }

  // ! The rows to draw in this frame, the next ones asked for; null once every row near the view is.
  #nextLimit(drawn: VirtualRangeType): VirtualRangeType | null {
    const now = performance.now();

    if (this.#holding || (!scrolling() && this.#limit === null)) {
      return null;
    }

    const layout = rowLayout(this.rows, this.#heightOf, this.#estimate, this.#source.gap());
    const between = (past: number): VirtualRangeType =>
      rowsBetween(
        this.rows,
        layout,
        (row) => this.#heightOf(row) ?? this.#estimate,
        this.#view.top - past,
        this.#view.top + this.#view.height + past,
      );
    const wanted = between(VIRTUAL_OVERSCAN_PX);
    const slow = this.#limit !== null && now - this.#steppedAt > SLOW_FRAME_MS;

    this.#steppedAt = now;

    const next = nextRows(
      drawn,
      wanted,
      between(0),
      slow ? 1 : Math.max(1, Math.floor(ITEMS_A_FRAME / this.#source.columns())),
    );

    if (next.start === wanted.start && next.end === wanted.end) {
      return null;
    }

    this.#schedule();

    return next;
  }

  // ! The page's scroller, for a list in its own box as for one at its whole height.
  get #body(): HTMLElement | null {
    return this.#source.size() === ListSize.BOX ? this.#page : this.#scroller;
  }

  // ! The list the page's view stands in keeps the page's scroll in place, the browser's own
  // anchoring off meanwhile: two of them would each correct the same move.
  #claim(): void {
    const body = this.#body;
    const box = this.#source.size() === ListSize.BOX ? this.#scroller : this.#element;

    if (!body || !box) {
      return;
    }

    const edge = body.getBoundingClientRect().top + body.clientTop;
    const { top, bottom } = box.getBoundingClientRect();
    const inside = top < edge && bottom > edge;

    if (inside && !keepers.has(body)) {
      keepers.set(body, this);
      body.style.overflowAnchor = "none";
    } else if (!inside) {
      this.#release(body);
    }
  }

  #release(body: HTMLElement): void {
    if (keepers.get(body) === this) {
      keepers.delete(body);
      body.style.overflowAnchor = "";
    }
  }

  // ! What the browser took back from a scroll left past its end.
  #lost(scroller: HTMLElement): number {
    return (this.#seen.get(scroller) ?? scroller.scrollTop) - scroller.scrollTop;
  }

  #scrollBy(scroller: HTMLElement, by: number): void {
    scroller.scrollTop += this.#lost(scroller) + by;
    this.#seen.set(scroller, scroller.scrollTop);
  }

  // ! The list's own scroll, `by` px further.
  #correct(by: number): void {
    const scroller = this.#scroller;

    if (!scroller) {
      return;
    }

    this.#owed += by;

    if (!scrolling()) {
      this.#settle();

      return;
    }

    this.#shift();
    this.#settleLater();
  }

  #shift(): void {
    if (this.#element) {
      this.#element.style.translate = this.#owed === 0 ? "" : `0 ${-this.#owed}px`;
    }
  }

  #settleLater(): void {
    clearTimeout(this.#settling);
    this.#settling = setTimeout(
      () => (scrolling() ? this.#settleLater() : this.#settle()),
      SCROLL_IDLE_MS,
    );
  }

  #settle(): void {
    clearTimeout(this.#settling);

    const owed = this.#owed;

    this.#owed = 0;
    this.#shift();

    if (owed !== 0 && this.#scroller) {
      this.#scrollBy(this.#scroller, owed);
    }
  }

  // ! What stands above the list grew or shrank: the page's scroll follows it.
  #keepPlace(): void {
    const body = this.#body;
    const box = this.#source.size() === ListSize.BOX ? this.#scroller : this.#element;

    if (!body || !box) {
      return;
    }

    const shifted = box === this.#element ? this.#owed : 0;
    const place = box.getBoundingClientRect().top + shifted - body.getBoundingClientRect().top;
    const offset = place + body.scrollTop;
    const moved = this.#offset === null ? 0 : offset - this.#offset;

    this.#offset = offset;

    if (Math.abs(moved) < MOVED_PX || this.#holding || keepers.get(body) !== this) {
      return;
    }

    if (body === this.#scroller) {
      this.#correct(moved);
    } else {
      this.#scrollBy(body, moved);
    }
  }

  // ! A row above the view that grows, shrinks, comes or goes never moves what is being read: the
  // scroll follows it before the next paint, once what stands above the list was followed. The row
  // under the pointer or the focus at the view's top keeps its own top (the reader just unfolded it).
  #keepReading(before: LaidRowsType, after: LaidRowsType): void {
    const element = this.#element;
    const scroller = this.#scroller;
    const body = this.#body;

    if (
      !element ||
      !scroller ||
      this.#holding ||
      (before.keys.length === after.keys.length &&
        before.tops.every(
          (top, row) => top === after.tops[row] && before.keys[row] === after.keys[row],
        ))
    ) {
      return;
    }

    this.#keepPlace();

    const edgeOf = (box: Element): number => box.getBoundingClientRect().top + box.clientTop;
    const own = edgeOf(scroller);
    const page = body ? edgeOf(body) : own;
    const lost = this.#lost(scroller) + (body && body !== scroller ? this.#lost(body) : 0);
    const top = Math.max(own, page) - edgeOf(element) + lost;

    if (top <= 0) {
      return;
    }

    const cut = before.tops.findLastIndex((rowTop) => rowTop < top);
    const drawn = element.children.item(after.keys.indexOf(before.keys[cut]) - this.span.start);
    const shift = readingShift(
      before,
      after,
      top,
      drawn?.matches(":hover, :focus-within") ? cut : null,
    );

    if (Math.abs(shift) < MOVED_PX) {
      return;
    }

    if (scroller === body) {
      if (keepers.get(body) === this) {
        this.#correct(shift);
      }

      return;
    }

    // ! The box scrolls as far as it can, what stands around it staying in place; the page takes
    // the rest, what the box itself grew or shrank by.
    const at = scroller.scrollTop + this.#lost(scroller) + this.#owed;
    const end = scroller.scrollHeight + this.#owed - scroller.clientHeight;
    const inBox = Math.min(Math.max(at + shift, 0), end) - at;

    if (Math.abs(inBox) >= MOVED_PX) {
      this.#correct(inBox);
    }

    if (body && own < page && Math.abs(shift - inBox) >= MOVED_PX && keepers.get(body) === this) {
      this.#scrollBy(body, shift - inBox);
    }
  }

  // ! The element holding the rows: its nearest scrolling ancestor (its box, else the page's
  // scroller, else the window) moves the view, its children's sizes are measured.
  readonly attach: Attachment<HTMLElement> = (element) => {
    this.#element = element;
    this.#scroller = scrollParent(element);
    this.#page =
      this.#source.size() === ListSize.BOX && this.#scroller ? scrollParent(this.#scroller) : null;

    const target: HTMLElement | Window = this.#scroller ?? window;
    const scrolled = (event: Event): void => {
      if (event.currentTarget instanceof HTMLElement) {
        this.#seen.set(event.currentTarget, event.currentTarget.scrollTop);
      }

      if (event.currentTarget === this.#scroller && this.#owed !== 0) {
        this.#settleLater();
      }

      this.#schedule();
    };
    const resized = new ResizeObserver(() => this.#schedule());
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

    $effect(() => {
      const before = this.#laid;

      this.#laid = this.#layout;

      if (before) {
        untrack(() => this.#keepReading(before, this.#layout));
      }
    });

    windows.add(this);
    target.addEventListener("scroll", scrolled, { passive: true });
    resized.observe(this.#scroller ?? document.documentElement);
    resized.observe(element);

    if (this.#page) {
      resized.observe(this.#page);
    }

    const body = this.#body;
    const placed = new ResizeObserver(() => this.#keepPlace());
    const watchPlace = (): void => {
      placed.disconnect();

      for (const content of body?.children ?? []) {
        placed.observe(content);
      }
    };
    const replaced = new MutationObserver(() => {
      watchPlace();
      this.#keepPlace();
    });

    if (body) {
      watchPlace();
      replaced.observe(body, { childList: true });
    }

    if (body && body !== target) {
      body.addEventListener("scroll", scrolled, { passive: true });
    }

    untrack(() => this.#follow());

    return () => {
      placed.disconnect();
      replaced.disconnect();
      body?.removeEventListener("scroll", scrolled);

      if (body) {
        this.#release(body);
      }

      windows.delete(this);
      target.removeEventListener("scroll", scrolled);
      resized.disconnect();
      measured.disconnect();
      cancelAnimationFrame(this.#frame);
      this.#frame = 0;
      this.#element = undefined;
      this.#laid = null;
      this.#offset = null;
      this.#owed = 0;
      clearTimeout(this.#settling);
    };
  };
}
