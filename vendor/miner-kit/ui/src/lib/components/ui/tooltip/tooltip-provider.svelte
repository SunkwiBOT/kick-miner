<script lang="ts">
  import { Tooltip as TooltipPrimitive } from "bits-ui";

  // ! Edited after generation: a tip only informs, and closes as the pointer leaves its trigger; the
  // pointer passes through it, so a control it lies over (the row above's) stays clickable.
  let {
    delayDuration = 0,
    disableHoverableContent = true,
    ...restProps
  }: TooltipPrimitive.ProviderProps = $props();
</script>

<TooltipPrimitive.Provider {delayDuration} {disableHoverableContent} {...restProps} />
