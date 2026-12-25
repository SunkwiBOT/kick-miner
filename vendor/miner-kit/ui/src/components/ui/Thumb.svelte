<script lang="ts" generics="S extends ThumbSize">
  import { cn } from "$lib/utils";
  import { avatarBackground } from "../../lib/avatar.utils";
  import Icon from "./Icon.svelte";
  import PictureInitials from "./PictureInitials.svelte";
  import {
    INLINE_PICTURE_HEIGHT_CLASSES,
    PICTURE_INITIALS_CLASSES,
    PICTURE_SHAPES,
    type PictureFallbackType,
    type PictureKind,
    THUMB_PIXELS,
    ThumbSize,
  } from "./picture.constants";

  // ! An icon has a size only in a box of fixed pixels: a picture sized by its text or its
  // parent falls back to initials.
  type ThumbPropsType = {
    src: string | null | undefined;
    kind: PictureKind;
    size: S;
    fallback: S extends ThumbSize.INLINE | ThumbSize.COVER ? { name: string } : PictureFallbackType;
    // ! What the picture stands on: the platform's default reward image is white and only reads on
    // the channel's colour.
    color?: string;
  };

  let { src, kind, size, fallback, color }: ThumbPropsType = $props();

  const ICON_SHARE = 0.5;

  const shown: PictureFallbackType = $derived(fallback);
  const box: ThumbSize = $derived(size);

  const shape = $derived(PICTURE_SHAPES[kind]);
  const pixels = $derived(
    box === ThumbSize.INLINE || box === ThumbSize.COVER ? null : THUMB_PIXELS[box],
  );
  const frame = $derived(
    cn(
      "shrink-0 bg-muted",
      shape.corners,
      box === ThumbSize.INLINE && INLINE_PICTURE_HEIGHT_CLASSES,
      box === ThumbSize.COVER && "w-full",
    ),
  );

  let failed = $state(false);

  $effect(() => {
    void src;
    failed = false;
  });
</script>

{#if src && !failed}
  <img
    data-picture={kind}
    class={cn(frame, "block", shape.fit, color && "p-[0.1em]")}
    style:height={pixels === null ? undefined : `${pixels}px`}
    style:aspect-ratio={shape.ratio}
    style:background-color={color}
    {src}
    alt=""
    loading="lazy"
    draggable="false"
    onerror={() => (failed = true)}
  />
{:else if "icon" in shown && pixels !== null}
  <span
    data-picture={kind}
    class={cn(frame, "flex items-center justify-center text-muted-foreground")}
    style:height="{pixels}px"
    style:aspect-ratio={shape.ratio}
  >
    <Icon name={shown.icon} size={Math.round(pixels * shape.ratio * ICON_SHARE)} />
  </span>
{:else}
  {@const name = "name" in shown ? shown.name : ""}
  <span
    data-picture={kind}
    class={cn(frame, "flex font-semibold", PICTURE_INITIALS_CLASSES)}
    style:height={pixels === null ? undefined : `${pixels}px`}
    style:aspect-ratio={shape.ratio}
    style:background-color={avatarBackground(name)}
    aria-hidden="true"
  >
    <PictureInitials {name} ratio={shape.ratio} />
  </span>
{/if}
