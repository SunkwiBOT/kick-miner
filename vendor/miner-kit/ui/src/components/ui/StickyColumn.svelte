<script lang="ts">
  import type { Snippet } from "svelte";

  import { cn } from "$lib/utils";
  import { overlay } from "../../lib/state/overlay.svelte";
  import { PAGE_CONTENT_ID } from "../layout/layout.constants";
  import { edgeFade } from "./edge-fade.utils";
  import {
    STICKY_COLUMN_CLASSES,
    STICKY_COLUMN_FILL_CLASSES,
    type StickyFrom,
  } from "./sticky-column.constants";

  // ! A side column that stays in view beside the page's main column while the page scrolls: never
  // taller than the page's view, it scrolls on its own past that, so its end is reached without
  // scrolling the main column to its bottom. `from`: the breakpoint of the grid that sets it beside
  // the main column. `fill`: it takes the whole room, a list inside it scrolling on its own. Its
  // pixel of padding keeps the ring around its cards clear of its scroll's clip.
  type StickyColumnPropsType = {
    from: StickyFrom;
    fill: boolean;
    class?: string;
    ref?: HTMLElement | null;
    children: Snippet;
  };

  let {
    from,
    fill,
    class: className,
    ref = $bindable(null),
    children,
  }: StickyColumnPropsType = $props();

  // ! What a bar pinned to the page's bottom (unsaved changes) or the toasts beside the column take
  // from the bottom of the page's view, plus the page's gap: the column ends above them, so neither
  // covers its last control.
  const covered = $derived.by(() => {
    const page = ref?.closest<HTMLElement>(`#${PAGE_CONTENT_ID}`);
    const band = overlay.toasts;

    if (!ref || !page) {
      return 0;
    }

    const box = ref.getBoundingClientRect();
    const toasts =
      band && box.left < band.right && box.right > band.left ? window.innerHeight - band.top : 0;
    const below = Math.max(overlay.bottom, toasts);

    if (below === 0) {
      return 0;
    }

    const style = getComputedStyle(page);
    const end = page.getBoundingClientRect().bottom - parseFloat(style.paddingBottom);
    const under = end - (window.innerHeight - below);

    return under > 0 ? under + parseFloat(style.rowGap) : 0;
  });
</script>

<div
  bind:this={ref}
  class={cn(
    "-m-px flex min-h-0 flex-col overflow-y-auto p-px",
    STICKY_COLUMN_CLASSES[from],
    fill && STICKY_COLUMN_FILL_CLASSES[from],
    className,
  )}
  style:--sticky-room="calc(100cqh - {covered}px)"
  data-sticky-column
  {@attach edgeFade}
>
  {@render children()}
</div>
