<script lang="ts">
  import { Popover, PopoverContent, PopoverTrigger } from "$lib/components/ui/popover";
  import { cn } from "$lib/utils";
  import { IconName } from "../../lib/icons.constants";
  import { HoverPopover } from "./hover-popover.svelte";
  import Icon from "./Icon.svelte";
  import RichText from "./RichText.svelte";

  // ! What a title leaves out, in a bubble on hover or press: a finger opens it too.
  type InfoTipPropsType = { title: string; text: string };

  let { title, text }: InfoTipPropsType = $props();

  const bubble = new HoverPopover();
</script>

<Popover bind:open={() => bubble.open, bubble.change}>
  <PopoverTrigger>
    {#snippet child({ props })}
      <button
        {...props}
        type="button"
        class={cn(
          "inline-flex size-5 shrink-0 cursor-help items-center justify-center rounded-sm text-muted-foreground transition-colors hover:text-foreground aria-expanded:text-foreground",
          "outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50",
        )}
        aria-label={title}
        data-info
        onclickcapture={bubble.press}
        onpointermove={(event: PointerEvent) => bubble.hover(event, true)}
        onpointerleave={(event: PointerEvent) => bubble.hover(event, false)}
      >
        <Icon name={IconName.INFO} size={14} />
      </button>
    {/snippet}
  </PopoverTrigger>
  <PopoverContent
    class="w-80 max-w-[calc(100vw-2rem)] p-3 text-hint text-muted-foreground"
    align="start"
    onpointerenter={(event) => bubble.hold(event, true)}
    onpointerleave={(event) => bubble.hold(event, false)}
  >
    <p><RichText {text} /></p>
  </PopoverContent>
</Popover>
