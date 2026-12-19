<script lang="ts">
  import type { GuidePointType } from "../../lib/guide/step-guide.utils";

  type GuidePointerPropsType = {
    point: GuidePointType;
    // ! Bumped each time the pointer clicks; shows a brief ring at its tip.
    clickKey: number;
    pressed: boolean;
  };

  let { point, clickKey, pressed }: GuidePointerPropsType = $props();
</script>

<!-- ! Hidden from screen readers: the caption under the stage says what it does. -->
<div
  aria-hidden="true"
  class="pointer-events-none absolute z-20 transition-[left,top] duration-700 ease-[cubic-bezier(0.37,0,0.63,1)]"
  style:left="{point.x * 100}%"
  style:top="{point.y * 100}%"
>
  {#if clickKey > 0}
    {#key clickKey}
      <span
        class="absolute -top-3.5 -left-3.5 size-7 animate-guide-pointer-click rounded-full border-2 border-primary opacity-0"
      ></span>
    {/key}
  {/if}
  <svg
    class="relative -mt-0.5 -ml-0.5 size-5 fill-foreground stroke-background transition-transform duration-100"
    class:scale-90={pressed}
    stroke-linejoin="round"
    stroke-width="1.5"
    viewBox="0 0 24 24"
  >
    <path d="M3 2v17.5l4.6-4.4 3.1 6.9 2.9-1.3-3.1-6.8H17z" />
  </svg>
</div>
