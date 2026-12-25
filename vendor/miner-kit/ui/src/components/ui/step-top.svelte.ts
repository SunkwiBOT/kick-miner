import type { Attachment } from "svelte/attachments";

import { scrollParent } from "./virtual-list.utils";

// ! On what a window's steps show: each step starts at its top, wherever the last one was left.
export const stepTop =
  (step: () => unknown): Attachment<HTMLElement> =>
  (node) => {
    $effect(() => {
      void step();
      scrollParent(node)?.scrollTo({ top: 0, behavior: "instant" });
    });
  };
