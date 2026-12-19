<script lang="ts">
  import { buttonVariants } from "$lib/components/ui/button";
  import { Popover, PopoverContent, PopoverTrigger } from "$lib/components/ui/popover";
  import { cn } from "$lib/utils";
  import type { CampaignStateViewType } from "../../lib/accounts/campaign-states.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import Icon from "../ui/Icon.svelte";
  import RichText from "../ui/RichText.svelte";
  import { badgeClasses } from "../ui/badge.constants";

  // ! One « Why? » badge per row, its bubble on hover or click: what chose the row (its reason's
  // label and sentence), then what delays it. Only a mouse hovers: a touch's emulated hover would
  // open the bubble its own tap then toggles shut. A press pins the bubble open (the hover may
  // already show it, the press never closes that one), a press on a pinned bubble closes it. The
  // press is the click itself, seen before the popover's own handler: a touch's click comes after
  // its pointerup by a task, so a flag that pointerup clears would miss it.
  type WhyBadgePropsType = {
    title: string;
    reasons: CampaignStateViewType[];
    delays: CampaignStateViewType[];
  };

  let { title, reasons, delays }: WhyBadgePropsType = $props();

  // ! Long enough to move the pointer from the badge onto its bubble.
  const LEAVE_MS = 150;

  let open = $state(false);
  let pinned = false;
  let pressed = false;
  let leave: ReturnType<typeof setTimeout> | undefined;

  const hover = (event: PointerEvent, inside: boolean): void => {
    if (event.pointerType !== "mouse") {
      return;
    }

    clearTimeout(leave);

    if (inside) {
      open = true;
    } else if (!pinned) {
      leave = setTimeout(() => (open = false), LEAVE_MS);
    }
  };

  // ! The popover's own changes: a press on the trigger pins or unpins the bubble, anything else
  // (Escape, a click outside, the keyboard on the trigger) opens or closes it as it says.
  const change = (next: boolean): void => {
    clearTimeout(leave);

    if (pressed) {
      pressed = false;
      pinned = !(open && pinned);
      open = pinned;

      return;
    }

    pinned = next && pinned;
    open = next;
  };
</script>

{#snippet line(view: CampaignStateViewType)}
  <li class="flex items-start gap-2">
    <span
      class={cn(
        "mt-0.5 inline-flex size-5 shrink-0 items-center justify-center rounded-full border",
        badgeClasses(view.meaning),
      )}
    >
      <Icon name={view.icon} size={12} />
    </span>
    <span class="flex flex-col text-sm leading-5">
      <span class="font-semibold">{view.text}</span>
      <span class="text-muted-foreground"><RichText text={view.hint} /></span>
    </span>
  </li>
{/snippet}

{#if reasons.length + delays.length > 0}
  <Popover bind:open={() => open, change}>
    <PopoverTrigger>
      {#snippet child({ props })}
        <button
          {...props}
          type="button"
          class={cn(
            buttonVariants({ variant: "ghost", size: "xs" }),
            "h-5 gap-1 rounded-4xl px-2 text-xs font-medium",
            "border-link/35 bg-primary-soft text-link not-disabled:not-aria-disabled:hover:text-link-hover aria-expanded:text-link-hover",
          )}
          onclickcapture={() => (pressed = true)}
          onpointerenter={(event) => hover(event, true)}
          onpointerleave={(event) => hover(event, false)}
          data-why-trigger
        >
          <Icon name={IconName.HELP} size={12} />{t.overview_why()}
        </button>
      {/snippet}
    </PopoverTrigger>
    <PopoverContent
      class="w-[22rem] gap-0 p-4"
      align="start"
      onpointerenter={(event) => hover(event, true)}
      onpointerleave={(event) => hover(event, false)}
    >
      <p class="mb-2 text-xs font-semibold tracking-wide text-muted-foreground uppercase">
        {title}
      </p>
      <ul class="m-0 flex list-none flex-col gap-2 p-0">
        {#each reasons as view (view.text)}{@render line(view)}{/each}
      </ul>
      {#if delays.length > 0}
        <p class="mt-3 mb-2 text-xs font-semibold tracking-wide text-muted-foreground uppercase">
          {t.overview_why_delays()}
        </p>
        <ul class="m-0 flex list-none flex-col gap-2 p-0">
          {#each delays as view (view.text)}{@render line(view)}{/each}
        </ul>
      {/if}
    </PopoverContent>
  </Popover>
{/if}
