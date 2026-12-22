<script lang="ts" generics="T extends string">
  import { Tabs, TabsList, TabsTrigger } from "$lib/components/ui/tabs";
  import RichText from "./RichText.svelte";
  import { number } from "../../lib/format.utils";
  import { strong } from "../../lib/text.utils";
  import Badge from "./Badge.svelte";
  import Icon from "./Icon.svelte";
  import Tip from "./Tip.svelte";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import type { IconName } from "../../lib/icons.constants";
  import { revealSegment, segmentId } from "./ui.utils";
  import { SEGMENT_CLASSES } from "./ui.constants";
  import { COUNT_ON_FILL_CLASSES, iconClasses } from "./badge.constants";
  import { edgeFade } from "./edge-fade.utils";

  // ! `disabled` + `tip`: the tab carries the tip itself with `aria-disabled`, never the native
  // `disabled`, so it stays reachable for its tip to open on hover and focus, and nothing but a
  // tab sits in the tablist; choosing it is ignored.
  // ! `meaning`: a decorative tint for the icon alone (never the label), the tab's own meaning
  // (a mining type, say), dropped once the tab is active (its filled surface already says it).
  type OptionType = {
    value: T;
    label: string;
    icon?: IconName;
    meaning?: BadgeMeaning;
    count?: number;
    total?: number;
    disabled?: boolean;
    tip?: string;
  };

  type SegmentedPropsType = {
    value: T;
    options: OptionType[];
    label: string;
    panel?: string;
    onchange: (value: T) => void;
  };

  let { value, options, label, panel, onchange }: SegmentedPropsType = $props();
  let strip = $state<HTMLDivElement>();

  // ! Again whenever the row changes width (counts and fonts arriving after it is drawn), which
  // moves the selected tab.
  $effect(() => {
    const row = strip;

    if (!row) {
      return;
    }

    const reveal = (): void => revealSegment(row, value);
    const observer = new ResizeObserver(reveal);

    reveal();
    observer.observe(row.firstElementChild ?? row);

    return () => observer.disconnect();
  });
</script>

{#snippet trigger(option: OptionType, tipProps: Record<string, unknown>)}
  <TabsTrigger
    {...tipProps}
    value={option.value}
    id={panel ? segmentId(panel, option.value) : undefined}
    aria-controls={panel}
    disabled={option.disabled && !option.tip}
    aria-disabled={option.disabled && option.tip ? "true" : undefined}
    class={SEGMENT_CLASSES}
  >
    {#if option.icon}<Icon
        name={option.icon}
        size={14}
        class={option.meaning && option.value !== value ? iconClasses(option.meaning) : undefined}
      />{/if}
    <RichText text={option.label} control={true} lead={option.icon} />
    {#if option.count !== undefined}<Badge
        text={strong(number(option.count))}
        widest={option.total === undefined ? undefined : [strong(number(option.total))]}
        meaning={BadgeMeaning.COUNT}
        class={option.value === value ? COUNT_ON_FILL_CLASSES : undefined}
      />{/if}
  </TabsTrigger>
{/snippet}

<Tabs
  class="max-w-full min-w-0"
  bind:value={
    () => value,
    (next) => {
      const option = options.find((item) => item.value === next);

      if (option && !option.disabled) {
        onchange(option.value);
      }
    }
  }
>
  <!-- ! One line that scrolls sideways, its scrollbar shown at rest, rather than tabs wrapping onto a second line. -->
  <div bind:this={strip} class="max-w-full overflow-x-auto overflow-y-hidden" {@attach edgeFade}>
    <TabsList
      aria-label={label}
      class="min-h-8 w-max justify-start group-data-horizontal/tabs:h-auto"
    >
      {#each options as option (option.value)}
        {#if option.disabled && option.tip}
          <Tip text={option.tip}>
            {#snippet children(tipProps)}{@render trigger(option, tipProps)}{/snippet}
          </Tip>
        {:else}
          {@render trigger(option, {})}
        {/if}
      {/each}
    </TabsList>
  </div>
</Tabs>
