<script lang="ts">
  import { Badge as BadgeRoot } from "$lib/components/ui/badge";
  import { cn } from "$lib/utils";
  import Icon from "./Icon.svelte";
  import LiveText from "./LiveText.svelte";
  import RichText from "./RichText.svelte";
  import Tip from "./Tip.svelte";
  import {
    BADGE_KIND_VARIANTS,
    BADGE_MARQUEE_PX_PER_SECOND,
    BADGE_MARQUEE_TRAVEL_SHARE,
    BADGE_SIZE_CLASSES,
    BadgeKind,
    type BadgeLook,
    BadgeSize,
    badgeClasses,
  } from "./badge.constants";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import { IconName } from "../../lib/icons.constants";
  import { richPlainText, type TextCategoryType } from "../../lib/text.utils";

  type BadgePropsType = {
    text: string;
    widest?: string[];
    // ! What it says, or one of the miners' own looks.
    meaning: BadgeMeaning | BadgeLook;
    icon?: IconName;
    // ! Several hints are parts of one line (`Tip`).
    hint?: string | string[];
    // ! What its text and its hint name with a picture, in order.
    categories?: TextCategoryType[];
    size?: BadgeSize;
    // ! Squeezed below its text, it wraps onto more lines instead of scrolling: a list row whose
    // badge has a line of its own.
    wraps?: boolean;
    class?: string;
  };

  let {
    text,
    widest,
    meaning,
    icon,
    hint,
    categories,
    size = BadgeSize.LABEL,
    wraps = false,
    class: className,
  }: BadgePropsType = $props();

  // ! A label stays on one line: a badge squeezed below its text scrolls it instead of cutting it. The
  // sites' weight, so a badge reads the same in the miners and on the sites.
  const classes = $derived(
    cn(
      badgeClasses(meaning),
      "max-w-full font-semibold",
      BADGE_SIZE_CLASSES[size],
      wraps && "h-auto min-h-5 whitespace-normal",
      className,
    ),
  );

  let overflow = $state(0);

  const marqueeSeconds = $derived(
    overflow / BADGE_MARQUEE_PX_PER_SECOND / BADGE_MARQUEE_TRAVEL_SHARE,
  );

  const tip = $derived.by(() => {
    const hints = hint === undefined ? [] : [hint].flat().filter(Boolean);
    const parts = overflow > 0 ? [richPlainText(text, [], [], categories ?? []), ...hints] : hints;

    return parts.length > 1 ? parts : parts[0];
  });

  // ! The text's own width against the room its clip leaves, again whenever either one resizes.
  const measure = (clip: HTMLElement): (() => void) => {
    const label = clip.firstElementChild as HTMLElement;

    // ! A badge left no room at all (undisplayed, or a screen-reader-only copy) is not laid out to be read.
    const update = (): void => {
      const style = getComputedStyle(clip);
      const room =
        clip.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);

      overflow = room > 0 ? Math.max(0, Math.ceil(label.offsetWidth - room)) : 0;
    };

    const observer = new ResizeObserver(update);

    observer.observe(clip);
    observer.observe(label);

    return () => observer.disconnect();
  };
</script>

{#snippet content()}
  {#if icon}<Icon name={icon} size={12} />{/if}
  {#if wraps}
    <span class="min-w-0 leading-3.5"><RichText {text} {categories} /></span>
  {:else}
    {@render scrolled()}
  {/if}
{/snippet}

{#snippet scrolled()}
  <!-- ! The padding keeps ink past the line box (Thai marks) inside the clip. -->
  <span class="-m-0.5 min-w-0 overflow-hidden p-0.5 leading-3.5" {@attach measure}>
    <span
      class="inline-block"
      data-marquee={overflow > 0 ? "" : undefined}
      style:--marquee-shift={`${overflow}px`}
      style:--marquee-duration={`${marqueeSeconds}s`}
    >
      {#if widest}<LiveText live={{ text, widest }} class="justify-items-center" />{:else}<RichText
          {text}
          {categories}
        />{/if}
    </span>
  </span>
{/snippet}

{#if tip}
  <Tip text={tip} {categories}>
    {#snippet children(props)}
      <BadgeRoot
        {...props}
        variant={BADGE_KIND_VARIANTS[BadgeKind.BADGE]}
        data-meaning={meaning}
        class={cn(classes, "cursor-help")}
      >
        {@render content()}
      </BadgeRoot>
    {/snippet}
  </Tip>
{:else}
  <BadgeRoot variant={BADGE_KIND_VARIANTS[BadgeKind.BADGE]} data-meaning={meaning} class={classes}>
    {@render content()}
  </BadgeRoot>
{/if}
