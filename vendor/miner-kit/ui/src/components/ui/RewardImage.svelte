<script lang="ts">
  import { cn } from "$lib/utils";
  import { PICTURE_SHAPES, PictureExemption, PictureKind } from "./picture.constants";

  type RewardImagePropsType = {
    url: string;
    color: string | undefined;
    size: number;
  };

  let { url, color, size }: RewardImagePropsType = $props();
</script>

<!-- ! The platform's default reward image is white and only reads on the channel's colour. -->
<span
  class={cn(
    "grid shrink-0 place-items-center",
    PICTURE_SHAPES[PictureKind.TILE].corners,
    !color && "bg-muted",
  )}
  style:width="{size}px"
  style:height="{size}px"
  style:background-color={color}
>
  <img
    data-picture-exempt={PictureExemption.IN_TILE}
    class="size-[80%] object-contain"
    src={url}
    alt=""
    loading="lazy"
  />
</span>
