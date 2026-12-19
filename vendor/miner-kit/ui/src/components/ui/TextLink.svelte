<script lang="ts">
  import type { Snippet } from "svelte";

  import { cn } from "$lib/utils";
  import type { LinkTargetType } from "../../lib/text.utils";
  import ExternalAnchor from "./ExternalAnchor.svelte";
  import { linkPair } from "./link-pair.svelte";
  import LinkText from "./LinkText.svelte";
  import { INLINE_PICTURE_CLASSES, INLINE_PICTURE_GAP_CLASSES } from "./ui.constants";
  import { inRunningText } from "./running-text.svelte";
  import {
    LINK_PICTURE_CLASSES,
    LINK_SIZES,
    LinkMark,
    LinkRest,
    LinkSize,
    LinkTone,
  } from "./link.constants";

  type TextLinkPropsType = {
    text: string;
    target:
      | (Extract<LinkTargetType, { url: string }> & { mark: LinkMark })
      | Extract<LinkTargetType, { open: () => void }>;
    size: LinkSize;
    tone?: LinkTone;
    rest?: LinkRest;
    lead?: Snippet;
  };

  let {
    text,
    target,
    size,
    tone = LinkTone.STRONG,
    rest = LinkRest.UNDERLINED,
    lead,
  }: TextLinkPropsType = $props();

  const pair = linkPair();

  // ! Its picture beside it in another cell (`LinkTwin`) reacts to the name's hover and keyboard focus too.
  const named = (active: boolean) => {
    if (pair) {
      pair.named = active;
    }
  };
  const focused = (event: FocusEvent) =>
    named(event.currentTarget instanceof Element && event.currentTarget.matches(":focus-visible"));
  const running = inRunningText();
  const mark = $derived("url" in target ? target.mark : LinkMark.NONE);
  const fit = $derived(lead !== undefined || mark !== LinkMark.NONE);
  const classes = $derived(
    cn(
      "group/link min-w-0 text-left",
      LINK_SIZES[size].text,
      fit && INLINE_PICTURE_GAP_CLASSES,
      fit &&
        (running
          ? "inline-flex max-w-full items-baseline align-baseline"
          : "inline-flex max-w-full items-center align-bottom"),
      !fit && "inline",
    ),
  );
</script>

{#snippet content()}
  {#if lead}<span
      class={cn(running ? INLINE_PICTURE_CLASSES : "inline-flex shrink-0", LINK_PICTURE_CLASSES)}
    >
      {@render lead()}
    </span>{/if}<LinkText {text} {mark} {size} {tone} {rest} {fit} />
{/snippet}

{#if "url" in target}
  <ExternalAnchor
    url={target.url}
    class={classes}
    dataTwinHover={pair?.hovered}
    onpointerenter={() => named(true)}
    onpointerleave={() => named(false)}
    onfocus={focused}
    onblur={() => named(false)}
  >
    {@render content()}
  </ExternalAnchor>
{:else}
  <button
    class={classes}
    type="button"
    data-twin-hover={pair?.hovered || undefined}
    onclick={target.open}
    onpointerenter={() => named(true)}
    onpointerleave={() => named(false)}
    onfocus={focused}
    onblur={() => named(false)}
  >
    {@render content()}
  </button>
{/if}
