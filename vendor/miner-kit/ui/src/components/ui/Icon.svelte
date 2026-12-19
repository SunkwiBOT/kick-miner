<script lang="ts">
  import { cn } from "$lib/utils";
  import {
    FILLED_ICONS,
    ICON_COLOR_CLASSES,
    ICON_SHAPE_CLASSES,
    ICONS,
    SPINNING_ICONS,
  } from "./icon-registry.constants";
  import type { IconName } from "../../lib/icons.constants";

  type IconPropsType = { name: IconName; size: number; class?: string };

  let { name, size, class: className }: IconPropsType = $props();

  const icon = $derived(ICONS[name]);
  // ! An icon's own colour first: a caller's colour wins only where the icon sits on a tone of its own (a chart's dot).
  // Never shrunk by a label beside it that wraps: an icon keeps its size in any row.
  const classes = $derived(
    cn(
      "shrink-0",
      ICON_COLOR_CLASSES[name],
      ICON_SHAPE_CLASSES[name],
      className,
      SPINNING_ICONS.has(name) && "animate-spin",
    ),
  );
</script>

{#if "path" in icon}
  <svg
    class={classes}
    data-icon={name}
    width={size}
    height={size}
    viewBox={icon.viewBox}
    fill="currentColor"
    aria-hidden="true"
  >
    <path d={icon.path} fill-rule="evenodd" />
  </svg>
{:else}
  {@const Lucide = icon}
  <Lucide
    class={classes}
    data-icon={name}
    {size}
    fill={FILLED_ICONS.has(name) ? "currentColor" : "none"}
    aria-hidden="true"
  />
{/if}
