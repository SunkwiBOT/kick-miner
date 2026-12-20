<script lang="ts">
  import type { Snippet } from "svelte";
  import { Progress as ProgressPrimitive } from "bits-ui";
  import { cn, type WithoutChildrenOrChild } from "$lib/utils.js";

  let {
    ref = $bindable(null),
    class: className,
    max = 100,
    value,
    children,
    ...restProps
  }: WithoutChildrenOrChild<ProgressPrimitive.RootProps> & { children?: Snippet } = $props();
</script>

<ProgressPrimitive.Root
  bind:ref
  data-slot="progress"
  class={cn(
    "bg-muted h-1 rounded-full relative flex w-full items-center overflow-x-hidden",
    className,
  )}
  {value}
  {max}
  {...restProps}
>
  <div
    data-slot="progress-indicator"
    class="progress-indicator bg-primary relative size-full flex-1 rounded-full"
    style:--progress={(100 * (value ?? 0)) / (max ?? 1)}
  >
    {@render children?.()}
  </div>
</ProgressPrimitive.Root>

<style>
  /* ! Fills from empty on mount, then glides to each new value: transform only, on the compositor. */
  .progress-indicator {
    transform: translateX(calc((var(--progress) - 100) * 1% * var(--progress-dir)));
    transition: transform var(--progress-fill-duration) var(--progress-fill-ease);
  }

  @starting-style {
    .progress-indicator {
      transform: translateX(calc(-100% * var(--progress-dir)));
    }
  }
</style>
