<script lang="ts">
  import { cn } from "$lib/utils";
  import PointsIcon from "./PointsIcon.svelte";
  import Value from "./Value.svelte";
  import { INLINE_PICTURE_CLASSES, INLINE_PICTURE_GAP_CLASSES } from "./ui.constants";

  type PointsAmountPropsType = { text: string; login: string | undefined };

  let { text, login }: PointsAmountPropsType = $props();
</script>

<span
  class={cn(
    "inline-flex items-baseline align-baseline whitespace-nowrap tabular-nums",
    INLINE_PICTURE_GAP_CLASSES,
  )}
  data-points-amount
>
  <span class={INLINE_PICTURE_CLASSES}><PointsIcon {login} /></span><Value {text} />
</span>
