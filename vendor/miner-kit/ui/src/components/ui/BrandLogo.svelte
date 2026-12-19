<script lang="ts">
  import { cn } from "$lib/utils";
  import { BrandLook, type BrandLogoType } from "../../lib/brands/brands.constants";
  import Icon from "./Icon.svelte";
  import {
    INLINE_PICTURE_HEIGHT_CLASSES,
    INLINE_PIXEL_MARK_SIZE_CLASSES,
    PICTURE_SHAPES,
    PictureExemption,
    PictureKind,
  } from "./picture.constants";

  type BrandLogoPropsType = { logo: BrandLogoType };

  let { logo }: BrandLogoPropsType = $props();

  const box = cn("inline-flex aspect-square shrink-0 select-none", INLINE_PICTURE_HEIGHT_CLASSES);
</script>

<!-- ! The app's pixel mark takes whole screen pixels per grid pixel, about the 1.15 em of every other
inline logo, its pixels kept square and hard-edged: none of its rows is ever dropped. -->
{#if logo.look === BrandLook.SERVICE}
  <span class={cn(box, "items-center justify-center", logo.tone)} data-brand-logo>
    <Icon name={logo.icon} size={16} class="size-full" />
  </span>
{:else if logo.look === BrandLook.MINER}
  <img
    data-picture-exempt={PictureExemption.LOGO}
    class={cn(
      "inline-flex shrink-0 select-none object-contain [image-rendering:pixelated]",
      INLINE_PIXEL_MARK_SIZE_CLASSES,
    )}
    src={logo.src}
    alt=""
    draggable="false"
    data-brand-logo
  />
{:else}
  <img
    data-picture-exempt={PictureExemption.LOGO}
    class={cn(
      box,
      logo.look === BrandLook.CHANNEL && [
        PICTURE_SHAPES[PictureKind.CHANNEL].corners,
        PICTURE_SHAPES[PictureKind.CHANNEL].fit,
      ],
    )}
    src={logo.src}
    alt=""
    draggable="false"
    data-brand-logo
  />
{/if}
