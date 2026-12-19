<script lang="ts">
  import type { Snippet } from "svelte";
  import { createAttachmentKey } from "svelte/attachments";

  import { Tooltip, TooltipContent, TooltipTrigger } from "$lib/components/ui/tooltip";
  import type { TextCategoryType, TextLinkType, TextPersonType } from "../../lib/text.utils";
  import Part from "./Part.svelte";
  import Parts from "./Parts.svelte";
  import RichText from "./RichText.svelte";
  import { isCut } from "./tip.utils";

  // ! Several texts are parts of one line, split by « · » (`Parts`).
  type TipPropsType = {
    text: string | string[];
    links?: TextLinkType[];
    people?: TextPersonType[];
    categories?: TextCategoryType[];
    children: Snippet<[Record<string, unknown>]>;
    // ! An information tip that only gives back what its trigger's box cuts (an ellipsis, a clamp).
    whenCut?: boolean;
    // ! True while the trigger's own popover is open: the tip, opened late by its delay, would
    // sit over that popover and take the first Escape meant for it.
    suppressed?: boolean;
  };

  let {
    text,
    links = [],
    people = [],
    categories = [],
    children,
    whenCut = false,
    suppressed = false,
  }: TipPropsType = $props();

  let open = $state(false);
  let trigger: HTMLElement | null = null;

  // ! Closed for good, not only hidden: it reopens on the next hover or focus, never by itself
  // when the popover closes under a pointer gone elsewhere.
  $effect(() => {
    if (suppressed) {
      open = false;
    }
  });

  const holder = createAttachmentKey();
  const hold = (node: HTMLElement): (() => void) => {
    trigger = node;

    return () => {
      trigger = null;
    };
  };
</script>

<Tooltip
  ignoreNonKeyboardFocus={true}
  bind:open={
    () => open && !suppressed,
    (next) => (open = next && !suppressed && (!whenCut || (trigger !== null && isCut(trigger))))
  }
>
  <TooltipTrigger>
    {#snippet child({ props })}{@render children({
        ...props,
        [holder]: hold,
        "data-tip-cut": whenCut ? "" : undefined,
      })}{/snippet}
  </TooltipTrigger>
  <TooltipContent>
    {#if typeof text === "string"}<RichText
        {text}
        {links}
        {people}
        {categories}
        plain={true}
      />{:else}<Parts>
        {#each text as part, index (index)}<Part>
            <RichText text={part} {links} {people} {categories} plain={true} />
          </Part>{/each}
      </Parts>{/if}
  </TooltipContent>
</Tooltip>
