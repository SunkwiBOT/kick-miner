<script lang="ts">
  import type { ExclusionRowType } from "../../../lib/accounts/exclusion-rows";
  import { ExclusionList } from "../../../lib/bindings/ExclusionList";
  import { IconName } from "../../../lib/icons.constants";
  import Icon from "../../ui/Icon.svelte";
  import Thumb from "../../ui/Thumb.svelte";
  import { PictureKind, ThumbSize } from "../../ui/picture.constants";

  // ! `large`: alone in a dialog. In a list row a category's box art is as tall as the row.
  type ExclusionPicturePropsType = { row: ExclusionRowType; large: boolean };

  let { row, large }: ExclusionPicturePropsType = $props();
</script>

{#if row.ref.list === ExclusionList.WORD}
  <span
    class={[
      "flex shrink-0 items-center justify-center rounded-md bg-muted text-muted-foreground",
      large ? "size-10" : "size-8",
    ]}
  >
    <Icon name={IconName.FILTER} size={large ? 18 : 15} />
  </span>
{:else if row.ref.list === ExclusionList.CATEGORY}
  <Thumb
    src={row.image}
    kind={large ? PictureKind.GAME : PictureKind.BOX_ART}
    size={large ? ThumbSize.MD : ThumbSize.XL}
    fallback={{ name: row.name }}
  />
{:else}
  <Thumb
    src={row.image}
    kind={PictureKind.TILE}
    size={large ? ThumbSize.MD : ThumbSize.LG}
    fallback={{ name: row.name }}
  />
{/if}
