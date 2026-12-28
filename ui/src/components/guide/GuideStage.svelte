<script lang="ts">
  import type { Snippet } from "svelte";

  import { GUIDE_COLORS_STYLE, GUIDE_STAGE_WIDTH_PX } from "../../lib/guide/step-guide.constants";
  import { plainText } from "../../lib/text.utils";
  import { cn } from "$lib/utils";
  import GuidePointer from "./GuidePointer.svelte";

  // ! A step's picture, named for a screen reader by the step's caption, with the pointer over it.
  // Drawn at one width and made smaller where there is less room, so that a phone shows the same
  // picture, whole.
  type GuideStagePropsType = {
    caption: string;
    target: string;
    layout: unknown;
    done: number;
    pressed: boolean;
    class: string;
    children: Snippet;
  };

  let {
    caption,
    target,
    layout,
    done,
    pressed,
    class: className,
    children,
  }: GuideStagePropsType = $props();

  let stage = $state<HTMLElement | null>(null);
  let width = $state(GUIDE_STAGE_WIDTH_PX);

  const zoom = $derived(Math.min(1, width / GUIDE_STAGE_WIDTH_PX));
</script>

<div
  bind:this={stage}
  bind:clientWidth={width}
  role="img"
  aria-label={plainText(caption)}
  style={GUIDE_COLORS_STYLE}
  class="relative aspect-video w-full overflow-hidden rounded-lg border border-input"
>
  <div class={cn("absolute inset-0 overflow-hidden", className)} style:zoom>
    {@render children()}
  </div>
  <GuidePointer
    {stage}
    selector={`[data-guide-target="${target}"]`}
    layout={[layout, zoom]}
    clickKey={done}
    {pressed}
  />
</div>
