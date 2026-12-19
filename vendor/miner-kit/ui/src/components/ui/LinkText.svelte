<script lang="ts">
  import { shownName } from "../../lib/i18n/i18n.svelte";
  import { cn } from "$lib/utils";
  import { IconName } from "../../lib/icons.constants";
  import Icon from "./Icon.svelte";
  import { linkPair } from "./link-pair.svelte";
  import {
    fadeLinkIconUnder,
    linkIconClipped,
    showLinkIconUnder,
    type LinkIconUnderType,
  } from "./link.utils";
  import {
    LINK_RESTS,
    LINK_SIZES,
    LINK_TONES,
    LinkMark,
    LinkRest,
    LinkSize,
    LinkTone,
  } from "./link.constants";

  type LinkTextPropsType = {
    text: string;
    mark: LinkMark;
    size: LinkSize;
    tone?: LinkTone;
    rest?: LinkRest;
    fit: boolean;
  };

  let {
    text,
    mark,
    size,
    tone = LinkTone.STRONG,
    rest = LinkRest.UNDERLINED,
    fit,
  }: LinkTextPropsType = $props();

  const pair = linkPair();
  const cuts = $derived(fit && LINK_SIZES[size].cuts);
  const before = $derived(mark === LinkMark.START);

  let name = $state<HTMLElement>();
  let holder = $state<HTMLElement>();
  let icon = $state<HTMLElement>();
  let row = $state<HTMLElement>();
  let under: LinkIconUnderType | null = null;

  const showUnder = (): void => {
    if (under) {
      showLinkIconUnder(under);
      under = null;
    }
  };

  // ! Always just beside the name, over what sits there (faded out under it) or over nothing: never over its
  // own characters. A cut name whose icon a box would clip there gets the icon's room inside its row
  // (`data-cut`): its ellipsis comes that much earlier, the icon right beside it.
  const place = (): void => {
    if (!holder || !icon || !name) {
      return;
    }

    showUnder();

    if (row) {
      row.removeAttribute("data-cut");
      row.toggleAttribute("data-cut", linkIconClipped(holder, icon, before));
    }

    under = fadeLinkIconUnder(name, icon, before);
  };

  // ! When the icon shows (`link-active`, the app's theme.css): its link pointed at, focused from the
  // keyboard, or its twin picture pointed at. A focus that is not visible (a click, a popover focusing its
  // first link) shows no icon: nothing beside the name fades out then.
  const SHOWN = ":hover, :focus-visible, [data-twin-hover]";

  let link: HTMLElement | null = null;

  // ! What it faded out shows again once nothing shows it any more (read after the focus moved on).
  const settle = (): void => {
    requestAnimationFrame(() => {
      if (!link?.matches(SHOWN)) {
        showUnder();
      }
    });
  };

  // ! Placed again each time it is about to show: the boxes that may clip it and the text beside it move
  // with the layout.
  const watchLink = (shown: HTMLElement): (() => void) | void => {
    const group = shown.closest<HTMLElement>(".group\\/link");

    if (!group) {
      return;
    }

    link = group;

    const focused = (): void => {
      if (group.matches(":focus-visible")) {
        place();
      }
    };

    group.addEventListener("pointerenter", place);
    group.addEventListener("focusin", focused);
    group.addEventListener("pointerleave", settle);
    group.addEventListener("focusout", settle);

    return () => {
      group.removeEventListener("pointerenter", place);
      group.removeEventListener("focusin", focused);
      group.removeEventListener("pointerleave", settle);
      group.removeEventListener("focusout", settle);
      showUnder();
    };
  };

  $effect(() => {
    if (pair?.hovered) {
      place();
    } else {
      settle();
    }
  });

  const textClasses = $derived(
    cn(
      // ! Pointed at or focused: the underline twice as thick and the text in the link colour; pressed, darker.
      "underline decoration-link decoration-[0.08em] underline-offset-3 transition-[color,text-decoration-thickness] duration-120 link-active:text-link link-active:decoration-[0.16em] group-active/link:text-[color-mix(in_oklab,var(--color-link)_88%,black)]",
      LINK_SIZES[size].text,
      LINK_TONES[tone],
      LINK_RESTS[rest],
      fit && LINK_SIZES[size].fit,
    ),
  );
</script>

<!-- ! Styled from the closest `group/link`: the link itself, or a wider block (a card) that is the link.
The icon takes no room and has no background: its empty holder sits at the first or last glyph, and the
icon is drawn from there just beside the name, over the text or the picture there, which fades out under
it (`link-icon-under`, links.css), or over nothing at a line's end; never over the name's own characters. -->
{#snippet externalIcon(holderClasses: string)}
  <span
    aria-hidden="true"
    class={cn("relative", holderClasses)}
    data-slot="external-link-anchor"
    bind:this={holder}
  >
    <span
      class={cn(
        "pointer-events-none absolute inset-y-0 z-1 my-auto inline-flex h-fit text-link opacity-0 transition-opacity link-active:pointer-events-auto link-active:opacity-100",
        before ? "end-px" : "start-px",
      )}
      data-slot="external-link-icon"
      bind:this={icon}
      {@attach watchLink}
    >
      <Icon name={IconName.EXTERNAL} size={LINK_SIZES[size].icon} />
    </span>
  </span>
{/snippet}

{#snippet label(classes: string)}
  <span class={classes} data-slot="external-link-label" data-link-rest={rest} bind:this={name}>
    {shownName(text)}
  </span>
{/snippet}

<!-- ! A name its box cuts: the icon's holder sits beside that box, which would clip it from inside. Where a box
around would clip the icon (`data-cut`), the row keeps its room (the icon and its 1 px) inside. -->
{#if cuts && mark !== LinkMark.NONE}
  <span
    class={cn(
      "flex min-w-0",
      before ? "data-cut:ps-(--link-icon-room)" : "data-cut:pe-(--link-icon-room)",
    )}
    style:--link-icon-room={`${LINK_SIZES[size].icon + 1}px`}
    bind:this={row}
  >
    {#if before}{@render externalIcon("w-0 shrink-0")}{/if}{@render label(
      textClasses,
    )}{#if mark === LinkMark.END}{@render externalIcon("w-0 shrink-0")}{/if}
  </span>
{:else}
  <span class={textClasses}>
    {#if before}{@render externalIcon("")}{/if}{@render label(
      "",
    )}{#if mark === LinkMark.END}{@render externalIcon("")}{/if}
  </span>
{/if}
