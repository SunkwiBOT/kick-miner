<script lang="ts">
  import { type Snippet, tick } from "svelte";
  import { createAttachmentKey } from "svelte/attachments";

  import { Tooltip, TooltipContent } from "$lib/components/ui/tooltip";
  import type { TextCategoryType, TextLinkType, TextPersonType } from "../../lib/text.utils";
  import Part from "./Part.svelte";
  import Parts from "./Parts.svelte";
  import RichText from "./RichText.svelte";
  import { tipAnchor } from "./tip-anchor";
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

  const id = $props.id();

  // ! The library's own tooltip, its floating layer included, is built at the tip's first opening: a
  // long list draws hundreds of triggers, and few ever open.
  let used = $state(false);
  let open = $state(false);
  let trigger = $state.raw<HTMLElement | null>(null);
  let over = false;
  let pressed = false;
  let touched = false;
  let focused = false;
  let revealing = false;
  let wanted = false;

  const place = $derived(tipAnchor(open ? trigger : null));

  // ! Closed for good, not only hidden: it reopens on the next hover or focus, never by itself
  // when the popover closes under a pointer gone elsewhere.
  $effect(() => {
    if (suppressed) {
      open = false;
    }
  });

  const close = (): void => {
    wanted = false;
    open = false;
    focused = false;
  };

  // ! What the tip hangs from scrolls away: it closes, except in the scroll the browser makes, in
  // the next frame, to bring a trigger reached by the keyboard into view.
  $effect(() => {
    if (!open) {
      return;
    }

    const scrolled = (event: Event): void => {
      if (!revealing && event.target instanceof Node && event.target.contains(trigger)) {
        close();
      }
    };

    window.addEventListener("scroll", scrolled, { capture: true, passive: true });

    return () => window.removeEventListener("scroll", scrolled, true);
  });

  // ! Mounted closed, then opened: the library tells the tip open before to close only on a change.
  const show = async (): Promise<void> => {
    if (suppressed || (whenCut && (trigger === null || !isCut(trigger)))) {
      return;
    }

    wanted = true;

    if (!used) {
      used = true;
      await tick();
    }

    open = wanted && !suppressed;
  };

  const release = (): void => {
    pressed = false;
  };

  const handlers = {
    // ! By the pointer's move, never by its entering: a trigger that comes under a still pointer (a
    // dialog opening, a list scrolling) opens nothing.
    onpointermove: (event: PointerEvent): void => {
      if (event.pointerType !== "touch" && !over) {
        over = true;
        focused = false;
        void show();
      }
    },
    onpointerleave: (): void => {
      over = false;

      if (!focused) {
        close();
      }
    },
    onpointerdown: (event: PointerEvent): void => {
      touched = event.pointerType === "touch";
      pressed = true;
      document.addEventListener("pointerup", release, { once: true });
      close();
    },
    onclick: close,
    onfocus: (event: FocusEvent): void => {
      if (
        !pressed &&
        !touched &&
        event.currentTarget instanceof HTMLElement &&
        event.currentTarget.matches(":focus-visible")
      ) {
        focused = true;
        revealing = true;
        requestAnimationFrame(() => (revealing = false));
        void show();
      }
    },
    onblur: (): void => {
      touched = false;
      close();
    },
  };

  const holder = createAttachmentKey();
  const hold = (node: HTMLElement): (() => void) => {
    trigger = node;

    return () => {
      trigger = null;
    };
  };
</script>

{@render children({
  ...handlers,
  [holder]: hold,
  tabindex: 0,
  "aria-describedby": open ? id : undefined,
  "data-slot": "tooltip-trigger",
  "data-state": open ? "open" : "closed",
  "data-tip-cut": whenCut ? "" : undefined,
})}

{#if used}
  <Tooltip
    bind:open={
      () => open,
      (next) => {
        if (next) {
          open = true;
        } else {
          close();
        }
      }
    }
  >
    <TooltipContent {id} customAnchor={place.anchor} side={place.side}>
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
{/if}
