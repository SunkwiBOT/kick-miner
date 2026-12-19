import { t } from "../../lib/i18n/i18n.svelte";
import { normalizeSearch } from "../../lib/search/search.utils";
import { EDGE_FADE_PX } from "./ui.constants";

// ! The command list's default fuzzy match keeps rows that share no word with the query.
export const matchOption = (_value: string, search: string, keywords?: string[]): number => {
  const query = normalizeSearch(search);

  if (!query) {
    return 1;
  }

  const label = normalizeSearch((keywords ?? []).join(" "));

  if (label.startsWith(query)) {
    return 1;
  }

  return label.includes(query) ? 0.5 : 0;
};

export const segmentId = (panel: string, value: string): string => `${panel}-${value}`;

const scrollToMiddle = (list: HTMLElement, option: HTMLElement): void => {
  const box = list.getBoundingClientRect();

  // ! The popover opens with a zoom: measured boxes are scaled, layout sizes are not.
  const scale = list.offsetHeight / box.height;
  const top = (option.getBoundingClientRect().top - box.top) * scale;

  list.scrollTop += top - (list.clientHeight - option.offsetHeight) / 2;
};

// ! bits-ui's command list only scrolls its value to the nearest edge, and `scrollIntoView` moves
// every scrolling ancestor: the list alone scrolls, its checked option to the middle. The list
// takes its height from the popover as it is positioned: centered again whenever that height changes.
export const centerOption = (list: HTMLElement, selector: string): (() => void) => {
  const observer = new ResizeObserver(() => {
    const option = list.querySelector<HTMLElement>(selector);

    if (option && list.scrollHeight > list.clientHeight) {
      scrollToMiddle(list, option);
    }
  });

  observer.observe(list);

  return () => observer.disconnect();
};

// ! Only the strip scrolls, to the active segment's nearest edge: `scrollIntoView` would move the page too.
export const revealSegment = (strip: HTMLElement, value: string): void => {
  const active = strip.querySelector<HTMLElement>(`[role=tab][data-value="${CSS.escape(value)}"]`);

  if (!active || strip.scrollWidth <= strip.clientWidth) {
    return;
  }

  const box = strip.getBoundingClientRect();
  const item = active.getBoundingClientRect();

  // ! Clear of the faded edge too, so the selected tab reads whole.
  if (item.left < box.left + EDGE_FADE_PX) {
    strip.scrollLeft += item.left - box.left - EDGE_FADE_PX;
  } else if (item.right > box.right - EDGE_FADE_PX) {
    strip.scrollLeft += item.right - box.right + EDGE_FADE_PX;
  }
};

export const YES_NO_CHOICES = [
  { value: true, label: () => t.common_yes() },
  { value: false, label: () => t.common_no() },
];
