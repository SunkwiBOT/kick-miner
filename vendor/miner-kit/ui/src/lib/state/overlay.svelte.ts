// ! The band the toast stack takes at the bottom of the window, in viewport pixels: from `top` down,
// between `left` and `right`.
export type ToastBandType = { top: number; left: number; right: number };

export const overlay = $state({ bottom: 0, unsaved: false, toasts: null as ToastBandType | null });

// ! A bar pinned to the window's bottom: the toasts and the menus keep clear of it while it shows.
export const holdBottom = (element: HTMLElement): (() => void) => {
  const measure = (): void => {
    overlay.bottom = Math.max(0, window.innerHeight - element.getBoundingClientRect().top);
  };

  const observer = new ResizeObserver(measure);

  observer.observe(element);
  window.addEventListener("resize", measure);
  measure();

  return () => {
    observer.disconnect();
    window.removeEventListener("resize", measure);
    overlay.bottom = 0;
  };
};
