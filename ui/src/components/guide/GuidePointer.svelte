<script lang="ts">
  import { pointOn, type GuidePointType } from "../../lib/guide/step-guide.utils";

  // ! The pointer rests on the middle of the stage's element `selector` names, read from that
  // element's own box once it is laid out (and scrolled into view), again whenever `layout`
  // changes or the stage resizes.
  type GuidePointerPropsType = {
    stage: HTMLElement | null;
    selector: string;
    layout: unknown;
    // ! Bumped each time the pointer clicks; shows a brief ring at its tip.
    clickKey: number;
    pressed: boolean;
  };

  let { stage, selector, layout, clickKey, pressed }: GuidePointerPropsType = $props();

  let point = $state<GuidePointType>({ x: 0.5, y: 0.5 });

  const place = (): void => {
    const element = stage?.querySelector<HTMLElement>(selector);

    if (stage && element) {
      point = pointOn(stage, element);
    }
  };

  $effect(() => {
    void [stage, selector, layout];

    const frame = window.requestAnimationFrame(place);

    return () => window.cancelAnimationFrame(frame);
  });

  $effect(() => {
    if (!stage) {
      return;
    }

    const observer = new ResizeObserver(place);

    observer.observe(stage);

    return () => observer.disconnect();
  });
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
