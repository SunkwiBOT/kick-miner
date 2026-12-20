import type { Attachment } from "svelte/attachments";

import { showSpotlight } from "../spotlight.svelte";
import { replaceSection, requestSection, sectionRequest } from "./address.svelte";
import { navigate } from "./router";
import type { Page } from "./state.constants";

// ! Long enough for a smooth scroll to reach a section; `scrollend` releases it sooner.
const HOLD_MS = 1_200;

// ! How far below the scroller's top a section's top counts as reached.
const REACHED_PX = 24;

const SCROLLABLE = /(auto|scroll)/;

let held = false;
let release: ReturnType<typeof setTimeout> | undefined;

// ! A summary link's own scroll: the spy waits for it to end, so the section clicked stays the
// one shown even when the page cannot bring it to the top (the last sections).
const holdSpy = (): void => {
  held = true;
  clearTimeout(release);
  release = setTimeout(() => (held = false), HOLD_MS);
};

// ! A summary link: the section goes in the address at once, then scrolls into view.
export const showSection = (section: string): void => {
  replaceSection(section);
  requestSection(section, true);
};

// ! A settings page opened at one of its sections, from another page: the spotlight, never for a
// page's own summary link (`showSection`), which the user already placed by scrolling there.
export const openSettingsSection = (page: Page, section: string, accountId?: string): void => {
  navigate(page, accountId);
  replaceSection(section);
  requestSection(section, false, true);
};

// ! A settings page opened at one setting, from another page: the panel holding that setting's
// row in the spotlight, not its whole section.
export const openSetting = (
  page: Page,
  section: string,
  setting: string,
  accountId?: string,
): void => {
  openSettingsCard(page, accountId);
  replaceSection(section);
  void showSpotlight([`[data-setting-row="${setting}"]`]);
};

// ! A settings page opened on one of its cards or rows, which brings itself into view: the section
// the page was left on is not scrolled to.
export const openSettingsCard = (page: Page, accountId?: string): void => {
  navigate(page, accountId);
  requestSection("", false);
};

const scrollerOf = (node: HTMLElement): HTMLElement | null => {
  let box = node.parentElement;

  while (box && !SCROLLABLE.test(getComputedStyle(box).overflowY)) {
    box = box.parentElement;
  }

  return box;
};

const USER_SCROLLS = ["wheel", "touchstart", "pointerdown", "keydown"] as const;

// ! A card asked for from another page (the padlock, the update badge), centred and focused. The page
// that just opened may still grow above it (a panel's data arriving): each time it does, the card
// is centred again, until the user scrolls or acts there, or the card leaves.
export const revealCard = (card: HTMLElement, focus: HTMLElement): void => {
  const scroller = scrollerOf(card);

  card.scrollIntoView({ block: "center", behavior: "smooth" });
  focus.focus({ preventScroll: true });

  if (!scroller) {
    return;
  }

  const stop = (): void => {
    observer.disconnect();

    for (const type of USER_SCROLLS) {
      scroller.removeEventListener(type, stop);
    }
  };
  // ! The observer's first report is each child's size as it is: only a later change moves the card.
  const heights = new Map<Element, number>();
  const observer = new ResizeObserver((entries) => {
    if (!card.isConnected) {
      stop();

      return;
    }

    let grown = false;

    for (const entry of entries) {
      const before = heights.get(entry.target);

      heights.set(entry.target, entry.contentRect.height);
      grown ||= before !== undefined && before !== entry.contentRect.height;
    }

    if (grown) {
      card.scrollIntoView({ block: "center", behavior: "instant" });
    }
  });

  for (const child of scroller.children) {
    observer.observe(child);
  }

  for (const type of USER_SCROLLS) {
    scroller.addEventListener(type, stop, { passive: true });
  }
};

// ! On the node holding a settings page's sections (each marked `data-section`): reports the last
// section whose top has passed the top of the scroller, or the last one once it is at its end,
// and writes it in the address as the user scrolls, never as an entry of the history. The first
// report, before any scroll, leaves the address as it came. A requested section
// (`sectionRequest`) is brought into view once laid out.
export const sectionSpy =
  (onactive: (section: string) => void): Attachment<HTMLElement> =>
  (node) => {
    const scroller = scrollerOf(node);

    if (!scroller) {
      return;
    }

    const sections = (): HTMLElement[] => [...node.querySelectorAll<HTMLElement>("[data-section]")];

    const update = (scrolled: boolean): void => {
      if (held) {
        return;
      }

      const top = scroller.getBoundingClientRect().top + REACHED_PX;
      const all = sections();
      const atEnd = scroller.scrollTop + scroller.clientHeight >= scroller.scrollHeight - 4;
      const passed = all.filter((element) => element.getBoundingClientRect().top <= top);
      const current = atEnd ? all.at(-1) : (passed.at(-1) ?? all[0]);
      const section = current?.dataset.section;

      if (section) {
        onactive(section);

        if (scrolled) {
          replaceSection(section);
        }
      }
    };
    const scrolled = (): void => update(true);
    const ended = (): void => {
      clearTimeout(release);
      held = false;
    };

    $effect(() => {
      const { section, smooth, spotlight } = sectionRequest;
      const target = sections().find((element) => element.dataset.section === section);

      if (!target) {
        return;
      }

      requestSection("", false);
      holdSpy();
      onactive(section);

      if (spotlight) {
        void showSpotlight([
          () => sections().find((element) => element.dataset.section === section) ?? null,
        ]);

        return;
      }

      requestAnimationFrame(() =>
        target.scrollIntoView({ block: "start", behavior: smooth ? "smooth" : "instant" }),
      );
    });

    update(false);
    scroller.addEventListener("scroll", scrolled, { passive: true });
    scroller.addEventListener("scrollend", ended);

    return () => {
      scroller.removeEventListener("scroll", scrolled);
      scroller.removeEventListener("scrollend", ended);
    };
  };
