<script lang="ts">
  import { initialsOf } from "../../lib/avatar.utils";

  type PictureInitialsPropsType = {
    name: string;
    // ! The box's width over its height, its initials drawn at a share of its height; null keeps
    // the font size around it.
    ratio: number | null;
  };

  let { name, ratio }: PictureInitialsPropsType = $props();

  const INITIALS_HEIGHT_SHARE = 40;
</script>

<!-- ! Out of the flow (its box positioned), or drawn: like the picture it stands for, the box has
no baseline of its own, so it lines up wherever that picture would. -->
{#if ratio === null}
  <span class="absolute inset-0 grid place-items-center leading-none" aria-hidden="true">
    {initialsOf(name)}
  </span>
{:else}
  <svg class="size-full" viewBox={`0 0 ${ratio * 100} 100`} aria-hidden="true">
    <text
      x="50%"
      y="50%"
      text-anchor="middle"
      dominant-baseline="central"
      text-rendering="geometricPrecision"
      fill="currentColor"
      font-size={INITIALS_HEIGHT_SHARE}
    >
      {initialsOf(name)}
    </text>
  </svg>
{/if}
