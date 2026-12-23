import type { Attachment } from "svelte/attachments";

// ! A row's controls stand in a column once the row is tall enough for them by its own content, which
// gives their width back to its text: never by making the row taller. Set, then read again, since the
// wider text can take fewer lines. The row alone is watched: its height follows its content's.
export const stackedControls: Attachment<HTMLElement> = (controls) => {
  const content = controls.previousElementSibling as HTMLElement;
  const fits = (): boolean => {
    const items = [...controls.children] as HTMLElement[];
    const gap = parseFloat(getComputedStyle(controls).rowGap) || 0;
    const column = items.reduce(
      (height, item) => height + item.offsetHeight,
      gap * (items.length - 1),
    );

    return content.offsetHeight >= column;
  };

  const observer = new ResizeObserver(() => {
    if (controls.childElementCount < 2) {
      return;
    }

    if (fits()) {
      controls.dataset.stacked = "";
    }

    if (controls.dataset.stacked !== undefined && !fits()) {
      delete controls.dataset.stacked;
    }
  });

  observer.observe(controls.parentElement as HTMLElement);

  return () => observer.disconnect();
};
