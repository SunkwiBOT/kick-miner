<script lang="ts">
  import { shownName } from "../../lib/i18n/i18n.svelte";
  import { BoxArtSize } from "../../lib/format.constants";
  import { boxArt } from "../../lib/format.utils";
  import LinkPair from "./LinkPair.svelte";
  import LinkTwin from "./LinkTwin.svelte";
  import TextLink from "./TextLink.svelte";
  import Thumb from "./Thumb.svelte";
  import { LinkMark, LinkSize } from "./link.constants";
  import { PictureKind, type ThumbSize } from "./picture.constants";
  import { INLINE_PICTURE_GAP_CLASSES } from "./ui.constants";
  import { cn } from "$lib/utils";

  type CategoryNamePropsType = {
    name: string;
    url: string | null;
    art: string | undefined;
    size: ThumbSize;
  };

  let { name, url, art, size }: CategoryNamePropsType = $props();

  const picture = $derived(boxArt(art, BoxArtSize.ROW));
</script>

{#snippet thumb()}
  <Thumb src={picture} kind={PictureKind.GAME} {size} fallback={{ name }} />
{/snippet}

<span
  class={cn("inline-flex max-w-full min-w-0 items-center align-middle", INLINE_PICTURE_GAP_CLASSES)}
  translate="no"
>
  {#if url}
    <LinkPair>
      <LinkTwin target={{ url }} live={false}>{@render thumb()}</LinkTwin>
      <TextLink text={name} target={{ url, mark: LinkMark.END }} size={LinkSize.MD} />
    </LinkPair>
  {:else}
    {@render thumb()}
    <span class="truncate">{shownName(name)}</span>
  {/if}
</span>
