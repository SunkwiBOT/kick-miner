<script lang="ts">
  import type { Snippet } from "svelte";
  import { Popover, PopoverContent, PopoverTrigger } from "$lib/components/ui/popover";
  import type { CampaignStateViewType } from "../../lib/accounts/campaign-states.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { HoverPopover } from "../ui/hover-popover.svelte";
  import WhyLine from "./WhyLine.svelte";

  // ! A bubble on hover or press (`HoverPopover`): its title, its reasons, what delays them, then
  // what it asks the user to do (`action`). `trigger` is the control that opens it.
  type ReasonPopoverPropsType = {
    title: string;
    reasons: CampaignStateViewType[];
    delays?: CampaignStateViewType[];
    trigger: Snippet<[Record<string, unknown>]>;
    action?: Snippet;
  };

  let { title, reasons, delays = [], trigger, action }: ReasonPopoverPropsType = $props();

  const bubble = new HoverPopover();
</script>

<Popover bind:open={() => bubble.open, bubble.change}>
  <PopoverTrigger>
    {#snippet child({ props })}
      {@render trigger({
        ...props,
        onclickcapture: bubble.press,
        onpointermove: (event: PointerEvent) => bubble.hover(event, true),
        onpointerleave: (event: PointerEvent) => bubble.hover(event, false),
      })}
    {/snippet}
  </PopoverTrigger>
  <PopoverContent
    class="w-[22rem] max-w-[calc(100vw-2rem)] gap-0 p-4"
    align="start"
    onpointerenter={(event) => bubble.hold(event, true)}
    onpointerleave={(event) => bubble.hold(event, false)}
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
