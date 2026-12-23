// ! A cross-page jump to a precise place: the whole screen dims and the target
// is outlined, until the user clicks, presses Escape, scrolls, or a few seconds pass. Reused by
// every such jump (a settings section opened from another page, a warning naming its fix
// elsewhere): one call, one look. `Spotlight.svelte` only renders `spotlightState.rect`.
import { tick } from "svelte";

export type SpotlightTargetType = string | (() => Element | null);

type SpotlightRectType = { top: number; left: number; width: number; height: number };

const FIND_TIMEOUT_MS = 2500;
const FIND_POLL_MS = 100;
const SCROLL_SETTLE_MS = 450;
const SHOW_MS = 3200;
const PADDING_PX = 6;
// ! A tag whose element takes focus natively, without `tabindex` added for it.
const FOCUSABLE_TAGS: Record<string, true> = {
  A: true,
  BUTTON: true,
  INPUT: true,
  SELECT: true,
  TEXTAREA: true,
};

const MODULE_SELECTOR = "[data-slot='card'], [data-section]";
// ! One item of a list (a campaign, a channel): ringed alone, never widened to its list's module.
const ITEM_ATTRIBUTE = "data-spotlight-item";

export const spotlightState = $state({ rect: null as SpotlightRectType | null, run: 0 });

// ! The first target that resolves to something on screen: a string is a selector, a function
// picks its own element (a row by its text, an ancestor of another target). The ring goes around
// the whole module the user is sent to, title included, wherever in it the target sits (a
// setting's row, a list, a group of switches), unless the target is one item of a list.
const resolve = (targets: readonly SpotlightTargetType[]): Element | null => {
  for (const target of targets) {
    const found = typeof target === "string" ? document.querySelector(target) : target();
    const box = found?.getBoundingClientRect();

    if (found && box && box.width > 0 && box.height > 0) {
      return found.hasAttribute(ITEM_ATTRIBUTE) ? found : (found.closest(MODULE_SELECTOR) ?? found);
    }
  }

  return null;
};

const sleep = (ms: number): Promise<void> => {
  const { promise, resolve: done } = Promise.withResolvers<void>();

  setTimeout(done, ms);

  return promise;
};

// ! Waits past a `scrollIntoView({ behavior: "smooth" })` call: its own scroll events must never
// dismiss the spotlight, so the scroll-to-dismiss listener (below) attaches only once the target's
// position has stopped moving, not after a guessed delay (a longer page's smooth scroll settles
// later than a short one).
const waitScrollSettled = async (element: Element): Promise<void> => {
  const until = Date.now() + SCROLL_SETTLE_MS * 4;
  let last = element.getBoundingClientRect().top;
  let stillFrames = 0;

  while (Date.now() < until && stillFrames < 3) {
    await sleep(SCROLL_SETTLE_MS / 3);

    const top = element.getBoundingClientRect().top;

    stillFrames = Math.abs(top - last) < 0.5 ? stillFrames + 1 : 0;
    last = top;
  }
};

// ! The page the jump just opened may still be laying itself out: retried for a short while.
const findSoon = async (targets: readonly SpotlightTargetType[]): Promise<Element | null> => {
  const until = Date.now() + FIND_TIMEOUT_MS;

  while (Date.now() < until) {
    const found = resolve(targets);

    if (found) {
      return found;
    }

    unfold(targets);
    await sleep(FIND_POLL_MS);
  }

  return null;
};

// ! A module folded into its title (`Panel`'s `fold`) opens before what it holds is looked for.
const unfold = (targets: readonly SpotlightTargetType[]): void => {
  const folds = [...document.querySelectorAll<HTMLElement>("[data-holds]")];

  folds.find((fold) => targets.includes(fold.dataset.holds ?? ""))?.click();
};

const measure = (element: Element): SpotlightRectType => {
  const box = element.getBoundingClientRect();
  const top = Math.max(box.top - PADDING_PX, 4);
  const left = Math.max(box.left - PADDING_PX, 4);

  return {
    top,
    left,
    width: Math.min(box.right + PADDING_PX, innerWidth - 4) - left,
    height: Math.min(box.bottom + PADDING_PX, innerHeight - 4) - top,
  };
};

// ! A click, Escape or a scroll calls this; so does a newer spotlight, which cancels an older one.
export const dismissSpotlight = (): void => {
  spotlightState.rect = null;
  spotlightState.run += 1;
};

// ! Finds the target (by selector or function), scrolls its module into view, outlines it while
// dimming the rest of the screen, and follows it there until dismissed or `SHOW_MS` passes. Returns
// the element ringed (or `null`), so a caller can still act on it (focus a field inside it).
export const showSpotlight = async (
  targets: readonly SpotlightTargetType[],
): Promise<Element | null> => {
  const run = ++spotlightState.run;

  spotlightState.rect = null;
  // ! The page the jump just opened replaces the old one first: never ring an element leaving.
  await tick();

  let element = await findSoon(targets);

  if (!element || run !== spotlightState.run) {
    return element;
  }

  // ! A part taller than the window shows its top, where its first rows are.
  const tall = element.getBoundingClientRect().height > innerHeight * 0.7;

  element.scrollIntoView({ block: tall ? "start" : "center", behavior: "smooth" });
  await waitScrollSettled(element);

  if (run !== spotlightState.run) {
    return element;
  }

  // ! Keyboard-reachable: a naturally focusable target takes focus, so Tab continues from it and
  // Escape dismisses it without hunting for it first.
  if (
    element instanceof HTMLElement &&
    (element.tabIndex >= 0 || Object.hasOwn(FOCUSABLE_TAGS, element.tagName))
  ) {
    element.focus({ preventScroll: true });
  }

  const stop = (): void => {
    if (run === spotlightState.run) {
      dismissSpotlight();
    }
  };
  const onKeydown = (event: KeyboardEvent): void => {
    if (event.key === "Escape") {
      stop();
    }
  };

  window.addEventListener("scroll", stop, { capture: true, passive: true });
  window.addEventListener("pointerdown", stop, { capture: true });
  window.addEventListener("keydown", onKeydown, { capture: true });

  const cleanup = (): void => {
    window.removeEventListener("scroll", stop, true);
    window.removeEventListener("pointerdown", stop, true);
    window.removeEventListener("keydown", onKeydown, true);
  };

  const until = Date.now() + SHOW_MS;

  // ! Follows the target while the page scrolls or resizes; stops on dismissal, timeout, or the
  // element leaving the page for good.
  const follow = (): void => {
    if (run !== spotlightState.run) {
      cleanup();

      return;
    }

    if (element && !element.isConnected) {
      element = resolve(targets);
    }

    if (Date.now() > until || !element) {
      spotlightState.rect = null;
      cleanup();

      return;
    }

    spotlightState.rect = measure(element);
    requestAnimationFrame(follow);
  };

  follow();

  return element;
};

// ! A target by its visible text, for parts with no stable attribute.
export const spotlightByText =
  (selector: string, text: string | RegExp): (() => Element | null) =>
  () =>
    Array.from(document.querySelectorAll(selector)).find((element) => {
      const content = element.textContent.trim();
      const box = element.getBoundingClientRect();
      const matches = typeof text === "string" ? content.includes(text) : text.test(content);

      return matches && box.width > 0 && box.height > 0;
    }) ?? null;

// ! The closest ancestor matching `selector` of a target found another way (a field's own card).
export const spotlightAround =
  (target: () => Element | null, selector: string): (() => Element | null) =>
  () =>
    target()?.closest(selector) ?? null;
