import type { Attachment } from "svelte/attachments";

let observer: IntersectionObserver | null = null;

const watched = (): IntersectionObserver =>
  (observer ??= new IntersectionObserver((entries) => {
    for (const { target, isIntersecting } of entries) {
      target.toggleAttribute("data-offscreen", !isIntersecting);
    }
  }));

// ! Marks what is scrolled out of view, so `motion.css` holds its bar's motion there.
export const holdOffscreen: Attachment<Element> = (element) => {
  const observing = watched();

  observing.observe(element);

  return () => {
    observing.unobserve(element);
    element.removeAttribute("data-offscreen");
  };
};
