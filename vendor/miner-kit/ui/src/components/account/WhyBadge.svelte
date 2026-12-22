<script lang="ts">
  import type { Snippet } from "svelte";
  import { buttonVariants } from "$lib/components/ui/button";
  import { Popover, PopoverContent, PopoverTrigger } from "$lib/components/ui/popover";
  import { cn } from "$lib/utils";
  import type { CampaignStateViewType } from "../../lib/accounts/campaign-states.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import Icon from "../ui/Icon.svelte";
  import { HoverPopover } from "../ui/hover-popover.svelte";
  import WhyLine from "./WhyLine.svelte";

  // ! One « Why? » badge per row, its bubble on hover or press (`HoverPopover`): what chose the
  // row (its reason's label and sentence), then what delays it. `action`: what the bubble asks the
  // user to do, under its lines.
  type WhyBadgePropsType = {
    title: string;
    reasons: CampaignStateViewType[];
    delays: CampaignStateViewType[];
    action?: Snippet;
  };

  let { title, reasons, delays, action }: WhyBadgePropsType = $props();

  const bubble = new HoverPopover();
</script>

{#if reasons.length + delays.length > 0}
  <Popover bind:open={() => bubble.open, bubble.change}>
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
          onclickcapture={bubble.press}
          onpointerenter={(event) => bubble.hover(event, true)}
          onpointerleave={(event) => bubble.hover(event, false)}
          data-why-trigger
        >
          <Icon name={IconName.HELP} size={12} />{t.overview_why()}
        </button>
      {/snippet}
    </PopoverTrigger>
    <PopoverContent
      class="w-[22rem] gap-0 p-4"
      align="start"
      onpointerenter={(event) => bubble.hover(event, true)}
      onpointerleave={(event) => bubble.hover(event, false)}
    >
      <p class="mb-2 text-xs font-semibold tracking-wide text-muted-foreground uppercase">
        {title}
      </p>
      <ul class="m-0 flex list-none flex-col gap-2 p-0">
        {#each reasons as view (view.text)}<WhyLine {view} />{/each}
      </ul>
      {#if delays.length > 0}
        <p class="mt-3 mb-2 text-xs font-semibold tracking-wide text-muted-foreground uppercase">
          {t.overview_why_delays()}
        </p>
        <ul class="m-0 flex list-none flex-col gap-2 p-0">
          {#each delays as view (view.text)}<WhyLine {view} />{/each}
        </ul>
      {/if}
      {#if action}<div class="mt-3 flex flex-wrap gap-2">{@render action()}</div>{/if}
    </PopoverContent>
  </Popover>
{/if}
