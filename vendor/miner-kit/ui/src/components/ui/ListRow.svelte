<script lang="ts">
  import { shownName } from "../../lib/i18n/i18n.svelte";
  import type { Snippet } from "svelte";

  import { cn } from "$lib/utils";
  import DetailLine from "./DetailLine.svelte";
  import LinkText from "./LinkText.svelte";
  import { LinkMark, LinkSize } from "./link.constants";
  import RichText from "./RichText.svelte";
  import type { TextCategoryType } from "../../lib/text.utils";
  import {
    RAISED_CLASSES,
    ROW_HOVER_CLASSES,
    ROW_SURFACE_CLASSES,
    STRETCHED_BUTTON_CLASSES,
  } from "./ui.constants";

  type ListRowPropsType = {
    title: string;
    // ! The title drawn as the entity itself (a channel's own link with its picture) instead of
    // `onopen`'s internal action: never both on the same row.
    heading?: Snippet;
    subtitle?: string;
    details?: string[];
    categories?: TextCategoryType[];
    lead?: Snippet;
    select?: Snippet;
    badges?: Snippet;
    below?: Snippet;
    trailing?: Snippet;
    // ! Labelled trailing buttons that would squeeze the title: under it when the row is narrow.
    stackTrailing?: boolean;
    onopen?: () => void;
    muted: boolean;
  };

  let {
    title,
    heading,
    subtitle,
    details,
    categories = [],
    lead,
    select,
    badges,
    below,
    trailing,
    stackTrailing = false,
    onopen,
    muted,
  }: ListRowPropsType = $props();
</script>

<div
  class={cn(
    "flex min-h-13 gap-3 border-b px-3 py-2.5 last:border-b-0",
    ROW_SURFACE_CLASSES,
    below ? "items-start" : "items-center",
    onopen && ROW_HOVER_CLASSES,
    stackTrailing && "@container flex-wrap",
  )}
  role="listitem"
>
  {#if select}<span class={cn(RAISED_CLASSES, "flex shrink-0 items-center")}>
      {@render select()}
    </span>{/if}
  <span
    class={cn(
      "flex min-w-0 flex-1 gap-3",
      below ? "items-start" : "items-center",
      muted && "opacity-55 grayscale",
    )}
  >
    {#if lead}{@render lead()}{/if}
    <span class="flex min-w-0 flex-1 flex-col gap-0.5">
      <span class="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1">
        {#if heading}
          {@render heading()}
        {:else if onopen}
          <button
            class={cn(STRETCHED_BUTTON_CLASSES, "group/link block min-w-0 truncate")}
            type="button"
            onclick={onopen}
          >
            <LinkText text={title} mark={LinkMark.NONE} size={LinkSize.MD} fit={true} />
          </button>
        {:else}
          <span class="truncate font-semibold">{shownName(title)}</span>
        {/if}
        {#if badges}<span class={cn(RAISED_CLASSES, "inline-flex max-w-full flex-wrap gap-1.5")}>
            {@render badges()}
          </span>{/if}
      </span>
      {#if subtitle}<span class="truncate text-xs text-muted-foreground">
          <RichText text={subtitle} {categories} />
        </span>{/if}
      {#if details}<DetailLine parts={details} {categories} />{/if}
      {#if below}<span class="mt-1 block">{@render below()}</span>{/if}
    </span>
  </span>
  {#if trailing}<span
      class={cn(
        RAISED_CLASSES,
        "flex shrink-0 items-center gap-1.5",
        stackTrailing && "@max-xl:w-full @max-xl:flex-wrap @max-xl:justify-end",
      )}
    >
      {@render trailing()}
    </span>{/if}
</div>
