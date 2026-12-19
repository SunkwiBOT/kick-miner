<script lang="ts">
  import { Tooltip as TooltipPrimitive } from "bits-ui";
  import { cn } from "$lib/utils.js";
  import type { WithoutChildrenOrChild } from "$lib/utils.js";
  import TooltipPortal from "./tooltip-portal.svelte";
  import type { ComponentProps } from "svelte";
  import { MENU_EDGE_GAP } from "../../../../components/ui/menu.constants";

  let {
    ref = $bindable(null),
    class: className,
    sideOffset = 6,
    side = "top",
    // ! Flipped, then shifted along, so it stays whole on screen, off the window's edges.
    collisionPadding = MENU_EDGE_GAP,
    children,
    arrowClasses,
    portalProps,
    ...restProps
  }: TooltipPrimitive.ContentProps & {
    arrowClasses?: string;
    portalProps?: WithoutChildrenOrChild<ComponentProps<typeof TooltipPortal>>;
  } = $props();
</script>

<!-- ! One tooltip look across the app, the « Why? » bubble's: the theme's popover surface, its
border and shadow, no inverted chip and no arrow (a regeneration keeps this). Never see-through: it
opens with a zoom and a slide only, never a fade, and closes at once, so the one closing is gone
before the next one shows over the same rows. Inside a dialog or a popover, Escape is theirs: the
first one closes the layer, never the tip alone. -->
<TooltipPortal {...portalProps}>
  <TooltipPrimitive.Content
    bind:ref
    data-slot="tooltip-content"
    {sideOffset}
    {side}
    {collisionPadding}
    escapeKeydownBehavior="defer-otherwise-close"
    class={cn(
      "data-open:animate-in data-open:zoom-in-95 data-[state=delayed-open]:animate-in data-[state=delayed-open]:zoom-in-95 data-[side=bottom]:slide-in-from-top-2 data-[side=left]:slide-in-from-right-2 data-[side=right]:slide-in-from-left-2 data-[side=top]:slide-in-from-bottom-2 inline-flex items-center gap-1.5 rounded-lg border px-3 py-2 text-sm leading-5 shadow-md has-data-[slot=kbd]:pr-1.5 **:data-[slot=kbd]:relative **:data-[slot=kbd]:isolate **:data-[slot=kbd]:z-50 **:data-[slot=kbd]:rounded-sm z-50 w-fit max-w-[22rem] origin-(--bits-tooltip-content-transform-origin) bg-popover text-popover-foreground",
      className,
    )}
    {...restProps}
  >
    {@render children?.()}
  </TooltipPrimitive.Content>
</TooltipPortal>
