<script lang="ts">
  import type { Snippet } from "svelte";

  import { Tooltip, TooltipContent } from "$lib/components/ui/tooltip";
  import { CHART_TOOLTIP_GAP_PX } from "./chart.constants";
  import { MENU_EDGE_GAP } from "../../ui/menu.constants";

  // ! A point floating-ui can measure without a real trigger element: the chart reports the
  // hovered or keyboard-picked point's own position, read fresh on every call so it tracks the
  // pointer or the chart's own scroll and resize without the caller rebuilding it each time.
  type MeasurableType = { getBoundingClientRect: () => DOMRect };

  type ChartTooltipPropsType = {
    id: string;
    anchor: MeasurableType;
    children: Snippet;
  };

  let { id, anchor, children }: ChartTooltipPropsType = $props();
</script>

<Tooltip open={true}>
  <!-- ! Portalled like every other floating surface (`Tip`, `Select`, `MultiSelect`): never clipped
  by the chart's own card, whichever side of the point it ends up on. The chart reports the
  point only, never a real DOM trigger, so `customAnchor` is the measurable floating-ui needs.
  It follows the pointer and lets it through, so nothing in it can be scrolled or clicked: it
  holds no scroll box and no link. -->
  <TooltipContent
    {id}
    role="tooltip"
    aria-live="polite"
    customAnchor={anchor}
    side="top"
    sideOffset={CHART_TOOLTIP_GAP_PX}
    collisionPadding={MENU_EDGE_GAP}
    updatePositionStrategy="always"
    class="pointer-events-none flex w-max max-w-72 flex-col gap-1.5 text-xs"
  >
    {@render children()}
  </TooltipContent>
</Tooltip>
