import { tick } from "svelte";
import { fromAction, type Attachment } from "svelte/attachments";
import { createSubscriber } from "svelte/reactivity";
import {
  SHADOW_ITEM_MARKER_PROPERTY_NAME,
  SOURCES,
  TRIGGERS,
  dragHandle,
  dragHandleZone,
  setAriaStrings,
  setKeyboardDragTrigger,
  type DndEvent,
} from "svelte-dnd-action";

import { cn } from "$lib/utils";
import { t } from "../../lib/i18n/i18n.svelte";
import { KeyboardKey } from "./field.constants";
import type { ListWindow } from "./list-window.svelte";
import { holdTwoFingerScroll } from "./two-finger-scroll";

export type SortableEntryType = { id: string; [SHADOW_ITEM_MARKER_PROPERTY_NAME]?: boolean };

// ! `pinned`: an item the list holds but the user does not move, and no other item moves past it.
// `aside`: one that has no place in the order: every other item moves past it, and no place, count
// or saved order includes it.
// `window`: the list draws only its rows near the view (`drawn`), the drag's library seeing those.
type SortableSourceType<T> = {
  items: () => T[];
  key: (item: T) => string;
  name: (item: T) => string;
  onreorder: (items: T[], moved: T) => void;
  pinned: (item: T) => boolean;
  aside?: (item: T) => boolean;
  window?: () => ListWindow;
};

export const SORTABLE_FLIP_MS = 180;

const SLIDE_EASING = "cubic-bezier(0.33, 1, 0.68, 1)";

// ! A new order shows at once and stays until `items` follows it, or this long at most.
const SETTLE_MS = 2000;
// ! « 1 » typed in a list of 12 may begin « 12 »: a second digit is waited for this long.
const PREFIX_WAIT_MS = 650;
const FLASH_ANIMATION = "reorder-flash";
// ! A drag ends with its pointer lifted over a grip: a tap this soon after it opens nothing.
const TAP_AFTER_DRAG_MS = 350;
// ! A finger held this long on a grip lifts its item; a shorter touch taps or scrolls.
const TOUCH_HOLD_MS = 150;
const DIGIT = /^[0-9]$/;

// ! Inline styles copied onto the lifted clone outweigh plain classes, hence the `!`.
const LIFTED_CLASSES =
  "rounded-lg! bg-card! shadow-[0_18px_40px_-12px_rgb(0_0_0/0.6),0_0_0_1px_color-mix(in_oklab,var(--primary)_60%,transparent)]!";
// ! The library hides the spot the item would land on: it shows as a dashed, empty slot instead.
const SLOT_CLASSES =
  "visible! bg-primary/10! outline-2 outline-dashed outline-primary/75 -outline-offset-3 *:invisible";

setKeyboardDragTrigger("space");

const same = (a: string[], b: string[]): boolean =>
  a.length === b.length && a.every((id, i) => id === b[i]);

// ! The one reordering behind every list or grid moved by its grips: a drag by mouse, finger
// (held a moment, a second finger scrolling) or keyboard (Space, then the arrows), the ↑ ↓ buttons
// around the grip, and the number mode, where a tap on a grip, Enter or a digit types a position
// and nothing is saved before « Save ». Each change reaches the caller as one item moved.
export class Sortable<T> {
  static #zones = 0;
  // ! The list the user last reached into: the library's announcements count its rows in the
  // whole list, not in the rows drawn.
  static #reached: ((position: number) => { position: number; count: number }) | null = null;
  // ! Its own type: an item lifted here never lands in another sortable on the page, such as the
  // Home's accounts behind a dialog's list.
  readonly #type = `sortable-${(Sortable.#zones += 1)}`;
  readonly #source: SortableSourceType<T>;

  readonly #byKey = $derived.by(
    () => new Map(this.#source.items().map((item) => [this.#source.key(item), item])),
  );
  readonly keys = $derived.by(() => [...this.#byKey.keys()].filter((id) => !this.#aside(id)));

  #order = $state<string[] | null>(null);
  // ! The order on screen: a move still on its way to `items` is already in it.
  readonly shown = $derived.by(() => {
    const order = this.#order;

    if (!order) {
      return this.keys;
    }

    const known = order.filter((id) => this.#byKey.has(id));

    return [...known, ...this.keys.filter((id) => !known.includes(id))];
  });
  // ! `shown` with the items that have no place: each stays after all those it came after.
  readonly lines = $derived.by(() => {
    const all = [...this.#byKey.keys()];

    if (!this.#order || all.length === this.keys.length) {
      return all.length === this.keys.length ? this.shown : all;
    }

    const places = new Map(this.shown.map((id, index) => [id, index]));
    const between: string[][] = Array.from({ length: this.shown.length + 1 }, () => []);
    let place = 0;

    for (const id of all) {
      const own = places.get(id);

      if (own === undefined) {
        between[place].push(id);
      } else {
        place = Math.max(place, own + 1);
      }
    }

    return [...between[0], ...this.shown.flatMap((id, index) => [id, ...between[index + 1]])];
  });

  #lifted = $state<SortableEntryType[] | null>(null);
  #liftedId: string | null = null;
  #liftStart: string[] = [];
  #droppedAt = 0;
  // ! Each entry's place when the entries were last read, and the entries that changed place then:
  // read while the list draws them, before it lays them out anew.
  #places = new Map<string, number>();
  #moves = new Set<string>();
  // ! The rows drawn in the page, in order, and where they stood before a move being drawn.
  #shownIds: string[] = [];
  #from: Map<string, DOMRect> | null = null;
  #slides: Animation[] = [];
  readonly entries = $derived.by((): SortableEntryType[] => {
    const entries = this.#lifted ?? this.lines.map((id) => ({ id }));
    const before = this.#places;

    this.#places = new Map(entries.map((entry, index) => [entry.id, index]));
    this.#moves = new Set(
      entries
        .filter((entry, index) => before.has(entry.id) && before.get(entry.id) !== index)
        .map((entry) => entry.id),
    );

    return entries;
  });

  // ! The entries drawn, from `start` in `entries`.
  readonly start = $derived.by(() => this.#source.window?.().span.start ?? 0);
  readonly drawn = $derived.by((): SortableEntryType[] => {
    const span = this.#source.window?.().span;

    return span ? this.entries.slice(span.start, span.end) : this.entries;
  });

  // ! Each entry's place among those that have one; for the others, that of the next one.
  readonly #placed = $derived.by(() => {
    const placed = new Map<string, number>();
    let place = 0;

    for (const entry of this.entries) {
      placed.set(entry.id, place);

      if (entry[SHADOW_ITEM_MARKER_PROPERTY_NAME] || !this.#aside(entry.id)) {
        place += 1;
      }
    }

    return placed;
  });

  // ! Where the entries the library last received start, and how many it got.
  #offset = 0;
  #passed = 0;
  // ! The library holds the items it moved itself: a move that changes nothing hands them back.
  #handBack = (): void => {};
  readonly #readAgain = createSubscriber((update) => {
    this.#handBack = update;
  });
  // ! The library's place among the drawn rows, as a place in the whole list: from the lifted
  // item's own on, the rows without a place are stepped over.
  readonly #place = (position: number): { position: number; count: number } => {
    const lines = this.lines;
    const from = this.#liftedId === null ? -1 : lines.indexOf(this.#liftedId);
    let at = position - 1 + this.#offset;

    while (at !== from && at >= 0 && at < lines.length && this.#aside(lines[at])) {
      at += Math.sign(at - from);
    }

    return {
      position: this.shown.indexOf(lines[at] ?? this.#liftedId) + 1,
      count: this.count(),
    };
  };

  dragging = $state(false);
  flash = $state<string | null>(null);
  announcement = $state("");
  #root: HTMLElement | undefined;

  numbering = $state(false);
  saving = $state(false);
  active = $state<string | null>(null);
  texts = $state<Partial<Record<string, string>>>({});
  invalid = $state<string | null>(null);
  #touched = $state<string[]>([]);
  #start: string[] = [];
  #prefixTimer: ReturnType<typeof setTimeout> | undefined;

  readonly moved = $derived.by(() =>
    this.numbering
      ? this.#touched.filter((id) => this.shown.indexOf(id) !== this.#start.indexOf(id)).length
      : 0,
  );

  // ! The positions the active item may take, 1-based, for the number mode's hint.
  readonly span = $derived.by((): [number, number] | null => {
    const index = this.active === null ? -1 : this.shown.indexOf(this.active);

    if (index < 0) {
      return null;
    }

    const [lo, hi] = this.#rangeOf(this.shown, index);

    return [lo + 1, hi + 1];
  });

  readonly #zone = fromAction(dragHandleZone<SortableEntryType>, () => ({
    items: this.#pass(),
    type: this.#type,
    flipDurationMs: SORTABLE_FLIP_MS,
    dropTargetStyle: {},
    zoneTabIndex: -1,
    delayTouchStart: TOUCH_HOLD_MS,
    // ! A tall card is held by its grip near its top: where the pointer is, not the card's middle,
    // says where it lands.
    useCursorForDetection: true,
    transformDraggedElement: (element?: HTMLElement) => {
      element?.classList.add(...LIFTED_CLASSES.split(" "));
    },
  }));

  readonly handle: Attachment<HTMLElement> = fromAction(dragHandle);

  constructor(source: SortableSourceType<T>) {
    this.#source = source;

    $effect.pre(() => {
      if (this.entries.length > 0 && this.#moves.size > 0) {
        this.#from = this.#rects();
      }
    });

    $effect(() => {
      this.#shownIds = this.drawn.map((entry) => entry.id);
      this.#slide();
      this.#moves = new Set();
    });
  }

  #rects(): Map<string, DOMRect> {
    const rows = this.#root?.children ?? [];

    return new Map(
      this.#shownIds.flatMap((id, index) =>
        rows[index] ? [[id, rows[index].getBoundingClientRect()] as const] : [],
      ),
    );
  }

  // ! Only an item whose place in the list changed slides there, and only by moving: one pushed by
  // a row above it growing (a language, a line it gained), or by rows drawn as the list scrolls,
  // stands at once, never squeezed nor stretched to its new size. One from farther than the window
  // is tall (a place typed far down) lands at once too, never flying across the list, and a field
  // focused in it is kept in view where it really stands. The rows are measured on a move alone,
  // never on a scroll: `animate:` would lay the whole list out anew at each row drawn.
  #slide(): void {
    const from = this.#from;

    if (!from) {
      return;
    }

    this.#from = null;

    for (const slide of this.#slides) {
      slide.cancel();
    }

    this.#slides = [];

    const to = this.#rects();

    for (const [index, id] of this.#shownIds.entries()) {
      const start = from.get(id);
      const end = to.get(id);

      if (!start || !end || !this.#moves.has(id)) {
        continue;
      }

      const x = start.left - end.left;
      const y = start.top - end.top;

      if ((x === 0 && y === 0) || Math.abs(y) > window.innerHeight) {
        continue;
      }

      const slide = this.#root?.children[index].animate(
        { transform: [`translate(${x}px, ${y}px)`, "none"] },
        { duration: SORTABLE_FLIP_MS, easing: SLIDE_EASING },
      );

      if (slide) {
        this.#slides.push(slide);
      }
    }
  }

  #pass(): SortableEntryType[] {
    this.#readAgain();

    const drawn = this.drawn;

    this.#offset = this.start;
    this.#passed = drawn.length;

    return [...drawn];
  }

  static #told({ position, count }: { position: number; count: number }): {
    position: number;
    count: number;
  } {
    return Sortable.#reached?.(position) ?? { position, count };
  }

  // ! The container whose direct children are the drawn entries, in their order.
  readonly zone: Attachment<HTMLElement> = (node) => {
    this.#root = node;
    this.#from = null;
    setAriaStrings({
      dragStarted: ({ itemLabel, ...place }) =>
        t.reorder_grabbed({ name: itemLabel, ...Sortable.#told(place) }),
      movedToPosition: ({ itemLabel, ...place }) =>
        t.reorder_position({ name: itemLabel, ...Sortable.#told(place) }),
      movedToZoneEnd: ({ itemLabel, ...place }) =>
        t.reorder_position({ name: itemLabel, ...Sortable.#told(place) }),
      movedToZoneStart: ({ itemLabel, ...place }) =>
        t.reorder_position({ name: itemLabel, ...Sortable.#told(place) }),
      dropped: ({ itemLabel, ...place }) =>
        t.reorder_dropped({ name: itemLabel, ...Sortable.#told(place) }),
      zoneActiveInstruction: t.reorder_instructions(),
    });
    this.#zone(node);

    const consider = (event: Event): void =>
      this.#consider(event as CustomEvent<DndEvent<SortableEntryType>>);
    const finalize = (event: Event): void =>
      this.#finalize(event as CustomEvent<DndEvent<SortableEntryType>>);
    const lit = (event: AnimationEvent): void => {
      if (event.animationName === FLASH_ANIMATION) {
        this.flash = null;
      }
    };
    const reached = (): void => {
      Sortable.#reached = this.#place;
    };
    const release = holdTwoFingerScroll();

    node.addEventListener("consider", consider);
    node.addEventListener("finalize", finalize);
    node.addEventListener("animationend", lit);
    node.addEventListener("pointerdown", reached, true);
    node.addEventListener("keydown", reached, true);
    node.addEventListener("focusin", reached, true);

    return () => {
      node.removeEventListener("consider", consider);
      node.removeEventListener("finalize", finalize);
      node.removeEventListener("animationend", lit);
      node.removeEventListener("pointerdown", reached, true);
      node.removeEventListener("keydown", reached, true);
      node.removeEventListener("focusin", reached, true);
      release();

      if (Sortable.#reached === this.#place) {
        Sortable.#reached = null;
      }
    };
  };

  // ! The key of the entry at `index` in `entries`: the lifted item's own for its slot.
  keyAt(index: number): string {
    const entry = this.entries[index];

    return entry[SHADOW_ITEM_MARKER_PROPERTY_NAME] ? (this.#liftedId ?? "") : entry.id;
  }

  // ! The library's entries, drawn from `#offset`, set back among the whole list's.
  #whole(drawn: SortableEntryType[]): SortableEntryType[] {
    const all = this.entries;

    return [...all.slice(0, this.#offset), ...drawn, ...all.slice(this.#offset + this.#passed)];
  }

  // ! A windowed list brings the item's row into view itself, from where the row stands while it
  // still slides there; without one, the focused element scrolls the page.
  #reveal(id: string): Promise<void> {
    return this.#source.window?.().reveal(this.lines.indexOf(id)) ?? Promise.resolve();
  }

  itemOf(entry: SortableEntryType): T | undefined {
    return this.#byKey.get(
      entry[SHADOW_ITEM_MARKER_PROPERTY_NAME] ? (this.#liftedId ?? "") : entry.id,
    );
  }

  nameOf(id: string): string {
    const item = this.#byKey.get(id);

    return item ? this.#source.name(item) : id;
  }

  pinned(id: string): boolean {
    const item = this.#byKey.get(id);

    return item !== undefined && this.#source.pinned(item);
  }

  #aside(id: string): boolean {
    const item = this.#byKey.get(id);

    return item !== undefined && (this.#source.aside?.(item) ?? false);
  }

  count(): number {
    return this.shown.length;
  }

  placeOf(entry: SortableEntryType): number {
    return this.#placed.get(entry.id) ?? 0;
  }

  // ! The lifted item's slot, and a moved item lighting up where it landed.
  rowClass(entry: SortableEntryType): string {
    return cn(
      entry[SHADOW_ITEM_MARKER_PROPERTY_NAME] && SLOT_CLASSES,
      this.flash === entry.id && FLASH_ANIMATION,
    );
  }

  upDisabled(index: number): boolean {
    return this.numbering || this.saving || this.#rangeOf(this.shown, index)[0] === index;
  }

  downDisabled(index: number): boolean {
    return this.numbering || this.saving || this.#rangeOf(this.shown, index)[1] === index;
  }

  move(from: number, to: number): void {
    const ids = this.shown;
    const next = this.#moved(ids, from, to);

    if (next) {
      void this.#settle(next, ids[from]);
    }
  }

  #rangeOf(ids: string[], index: number): [number, number] {
    let lo = index;
    let hi = index;

    while (lo > 0 && !this.pinned(ids[lo - 1])) {
      lo--;
    }

    while (hi < ids.length - 1 && !this.pinned(ids[hi + 1])) {
      hi++;
    }

    return [lo, hi];
  }

  #moved(ids: string[], from: number, to: number): string[] | null {
    const [lo, hi] = this.#rangeOf(ids, from);
    const at = Math.max(lo, Math.min(hi, to));

    if (at === from) {
      return null;
    }

    const next = [...ids];

    next.splice(at, 0, ...next.splice(from, 1));

    return next;
  }

  #commit(next: string[], moved: string): void {
    const item = this.#byKey.get(moved);

    if (item) {
      this.#source.onreorder(
        next.map((id) => this.#byKey.get(id) as T),
        item,
      );
    }
  }

  #until(expected: string[]): Promise<void> {
    const { promise, resolve } = Promise.withResolvers<void>();
    const started = performance.now();
    const check = (): void => {
      if (same(this.keys, expected) || performance.now() - started > SETTLE_MS) {
        resolve();
      } else {
        requestAnimationFrame(check);
      }
    };

    check();

    return promise;
  }

  #announce(id: string, ids: string[]): void {
    this.announcement = t.reorder_position({
      name: this.nameOf(id),
      position: ids.indexOf(id) + 1,
      count: ids.length,
    });
  }

  async #settle(next: string[], moved: string): Promise<void> {
    this.#order = next;
    this.flash = moved;
    this.#announce(moved, next);
    this.#commit(next, moved);
    void this.#reveal(moved);
    await this.#until(next);

    if (this.#order === next && !this.numbering && !this.saving && !this.dragging) {
      this.#order = null;
    }
  }

  #consider(event: CustomEvent<DndEvent<SortableEntryType>>): void {
    const { items, info } = event.detail;

    if (info.trigger === TRIGGERS.DRAG_STOPPED) {
      this.dragging = false;
      this.#lifted = null;
      void this.focusGrip(String(info.id));

      return;
    }

    if (!this.dragging) {
      this.#liftStart = [...this.shown];
      this.dragging = true;
    }

    this.#liftedId = String(info.id);
    this.#lifted = this.#whole(items).filter(
      (entry) => entry[SHADOW_ITEM_MARKER_PROPERTY_NAME] || this.#byKey.has(entry.id),
    );
  }

  // ! A pointer drop ends the drag; each arrow of a keyboard drag lands here too, the drag going
  // on until Space or Escape. The landing spot is kept within the item's pinned bounds.
  #finalize(event: CustomEvent<DndEvent<SortableEntryType>>): void {
    const { items, info } = event.detail;
    const id = String(info.id);
    const base = this.#lifted ? this.#liftStart : this.shown;
    const from = base.indexOf(id);
    const whole = this.#whole(items);
    const at = whole.findIndex((entry) => entry.id === id);
    let to = whole.slice(0, at).filter((entry) => !this.#aside(entry.id)).length;

    // ! One arrow is one place, whatever stands between two items.
    if (info.source === SOURCES.KEYBOARD && to === from) {
      to += Math.sign(at - this.lines.indexOf(id));
    }

    const next = from < 0 ? null : this.#moved(base, from, to);

    this.#lifted = null;
    this.#droppedAt = performance.now();

    if (info.source === SOURCES.POINTER) {
      this.dragging = false;
    }

    // ! Nothing moved: the row keeps the focus, and the next arrow still moves it.
    if (!next) {
      this.#handBack();

      return;
    }

    void this.#settle(next, id);

    if (info.source === SOURCES.KEYBOARD) {
      void this.focusGrip(id);
    }
  }

  async focusGrip(id: string): Promise<void> {
    await this.#reveal(id);
    await tick();

    const grip = this.#root?.querySelector<HTMLElement>(`[data-sortable-grip="${CSS.escape(id)}"]`);

    grip?.focus({ preventScroll: this.#source.window !== undefined });
  }

  async #focusInput(id: string, select: boolean): Promise<void> {
    await this.#reveal(id);
    await tick();

    const input = this.#root?.querySelector<HTMLInputElement>(
      `[data-sortable-input="${CSS.escape(id)}"]`,
    );

    if (!input) {
      return;
    }

    input.focus({ preventScroll: true });

    if (!this.#source.window) {
      input.scrollIntoView({ block: "nearest" });
    }

    if (select) {
      input.select();
    } else {
      input.setSelectionRange(input.value.length, input.value.length);
    }
  }

  open(id: string, digit?: string): void {
    if (this.saving || this.pinned(id)) {
      return;
    }

    if (!this.numbering) {
      this.numbering = true;
      this.#start = [...this.shown];
      this.#order = [...this.shown];
      this.texts = {};
      this.#touched = [];
    }

    this.active = id;
    this.invalid = null;

    if (digit) {
      this.type(id, digit);
    }

    void this.#focusInput(id, !digit);
  }

  // ! A tap, a click or Enter on a grip opens the number mode; one ending a drag does not.
  tap(id: string): void {
    if (!this.dragging && performance.now() - this.#droppedAt > TAP_AFTER_DRAG_MS) {
      this.open(id);
    }
  }

  gripKey(event: KeyboardEvent, id: string): void {
    if (this.dragging) {
      return;
    }

    if (DIGIT.test(event.key)) {
      event.preventDefault();
      this.open(id, event.key);
    } else if (event.key === KeyboardKey.ENTER) {
      event.preventDefault();
      this.open(id);
    }
  }

  chipKey(event: KeyboardEvent, id: string): void {
    if (event.key === KeyboardKey.ESCAPE) {
      event.preventDefault();
      this.cancel();
    } else if (DIGIT.test(event.key)) {
      event.preventDefault();
      this.open(id, event.key);
    }
  }

  // ! The item moves as soon as the typed position is whole, a short wait when one more digit
  // could still make another position.
  type(id: string, raw: string): void {
    clearTimeout(this.#prefixTimer);
    this.texts = { ...this.texts, [id]: raw };
    this.invalid = null;

    const wanted = Number(raw);
    const [lo, hi] = this.#rangeOf(this.shown, this.shown.indexOf(id));

    if (raw === "" || wanted < lo + 1 || wanted > hi + 1) {
      if (raw !== "" && wanted * 10 > hi + 1) {
        this.invalid = id;
      }

      return;
    }

    if (wanted * 10 <= hi + 1) {
      this.#prefixTimer = setTimeout(() => this.#apply(id), PREFIX_WAIT_MS);
    } else {
      this.#apply(id);
    }
  }

  #apply(id: string): void {
    clearTimeout(this.#prefixTimer);

    const raw = this.texts[id];

    if (raw === undefined) {
      return;
    }

    const from = this.shown.indexOf(id);
    const [lo, hi] = this.#rangeOf(this.shown, from);
    const wanted = Number(raw);

    if (raw === "" || !Number.isInteger(wanted) || wanted < lo + 1 || wanted > hi + 1) {
      this.invalid = id;

      return;
    }

    this.invalid = null;
    this.texts = Object.fromEntries(Object.entries(this.texts).filter(([other]) => other !== id));

    const next = this.#moved(this.shown, from, wanted - 1);

    if (!next) {
      return;
    }

    this.#order = next;
    this.#touched = this.#touched.includes(id) ? this.#touched : [...this.#touched, id];
    this.flash = id;
    this.#announce(id, next);
    void this.#focusInput(id, false);
  }

  inputKey(event: KeyboardEvent, id: string): void {
    if (event.key === KeyboardKey.ESCAPE) {
      event.preventDefault();
      this.cancel();
    } else if (event.key === KeyboardKey.ENTER) {
      event.preventDefault();

      if (this.texts[id] === undefined) {
        this.save();
      } else {
        this.#apply(id);
      }
    } else if (event.key === KeyboardKey.ARROW_UP || event.key === KeyboardKey.ARROW_DOWN) {
      event.preventDefault();
      this.texts = {
        ...this.texts,
        [id]: String(this.shown.indexOf(id) + (event.key === KeyboardKey.ARROW_UP ? 0 : 2)),
      };
      this.#apply(id);
    }
  }

  #close(): void {
    clearTimeout(this.#prefixTimer);
    this.numbering = false;
    this.active = null;
    this.texts = {};
    this.invalid = null;
  }

  save(): void {
    for (const id of Object.keys(this.texts)) {
      this.#apply(id);
    }

    const target = [...this.shown];

    this.#close();
    this.announcement = t.reorder_saved();

    if (same(target, this.keys)) {
      this.#order = null;
    } else {
      void this.#replay(target);
    }
  }

  cancel(): void {
    if (!this.numbering) {
      return;
    }

    this.#close();
    this.#order = null;
    this.announcement = t.reorder_restored();
  }

  // ! The saved order is replayed as single moves, each the one the caller already saves, each
  // waited for before the next.
  async #replay(target: string[]): Promise<void> {
    this.saving = true;
    this.#order = target;

    // ! The items typed first, each straight to its place (one item sent to place 40 is one move,
    // not the 39 others stepping up), then whatever still differs, one place at a time.
    const typed = this.#touched
      .map((id) => target.indexOf(id))
      .filter((at) => at >= 0)
      .sort((a, b) => a - b);

    for (const i of [...typed, ...target.keys()]) {
      const current = this.keys;
      const from = current.indexOf(target[i]);

      if (from < 0 || from === i) {
        continue;
      }

      const next = [...current];

      next.splice(i, 0, ...next.splice(from, 1));
      this.#commit(next, target[i]);
      await this.#until(next);
    }

    this.saving = false;
    this.#order = null;
  }
}
