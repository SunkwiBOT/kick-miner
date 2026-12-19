<script lang="ts">
  import { cn } from "$lib/utils";
  import { TILE_CLASSES, TILE_INTERACTIVE_CLASSES } from "./ui.constants";
  import { shownName } from "../../lib/i18n/i18n.svelte";
  import LinkText from "./LinkText.svelte";
  import { LinkMark, LinkSize } from "./link.constants";
  import RichText from "./RichText.svelte";
  import Thumb from "./Thumb.svelte";
  import Tip from "./Tip.svelte";
  import { nameText } from "../../lib/text.utils";
  import { PictureKind, ThumbSize } from "./picture.constants";

  // ! `cover`: a card with the picture across its whole width (a claimed reward's own art);
  // otherwise a compact tile, the picture beside its name (a chat badge, at most 72 px).
  type BadgeTilePropsType = {
    image: string | null | undefined;
    title: string;
    details?: string[];
    small?: boolean;
    tooltip?: boolean;
    cover?: boolean;
    onclick?: () => void;
  };

  let {
    image,
    title,
    details = [],
    small = false,
    tooltip = false,
    cover = false,
    onclick,
  }: BadgeTilePropsType = $props();

  const box = $derived(
    cover ? "flex min-w-0 flex-col overflow-hidden rounded-lg border" : TILE_CLASSES,
  );
</script>

{#snippet content(interactive: boolean)}
  <Thumb
    src={image}
    kind={PictureKind.TILE}
    size={cover ? ThumbSize.COVER : ThumbSize.MD}
    fallback={{ name: title }}
  />
  <span class={cn("flex min-w-0 flex-col", cover && "gap-0.5 p-2")}>
    {#if interactive}
      <LinkText
        text={title}
        mark={LinkMark.NONE}
        size={small ? LinkSize.SM : LinkSize.MD}
        fit={true}
      />
    {:else}
      <span class={cn("min-w-0 truncate font-semibold", small ? "text-xs" : "text-sm")}>
        {shownName(title)}
      </span>
    {/if}
    {#each details as detail, index (index)}<span
        class="min-w-0 truncate text-xs text-muted-foreground"
      >
        <RichText text={detail} plain={interactive} />
      </span>{/each}
  </span>
{/snippet}

{#snippet tile(props: Record<string, unknown>)}
  {#if onclick}
    <button {...props} class={cn(box, TILE_INTERACTIVE_CLASSES)} type="button" {onclick}>
      {@render content(true)}
    </button>
  {:else}
    <div {...props} tabindex="-1" class={box}>
      {@render content(false)}
    </div>
  {/if}
{/snippet}

<!-- ! A cut title reads whole in its tip. -->
{#if tooltip}
  <Tip text={nameText(title)} whenCut={true}>
    {#snippet children(props)}{@render tile(props)}{/snippet}
  </Tip>
{:else}
  {@render tile({})}
{/if}
