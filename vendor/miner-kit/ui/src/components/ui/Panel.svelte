<script lang="ts" module>
  // ! A module folded into its title: `holds`, the selector of what it hides, for a jump to it.
  export type PanelFoldType = { open: boolean; holds?: string; toggle: () => void };
</script>

<script lang="ts">
  import type { Snippet } from "svelte";

  import { cn } from "$lib/utils";

  import {
    Card,
    CardAction,
    CardContent,
    CardDescription,
    CardHeader,
    CardTitle,
  } from "$lib/components/ui/card";
  import { number } from "../../lib/format.utils";
  import { strong, type TextLinkType } from "../../lib/text.utils";
  import Badge from "./Badge.svelte";
  import Icon from "./Icon.svelte";
  import RichText from "./RichText.svelte";
  import { STRETCHED_BUTTON_CLASSES } from "./ui.constants";
  import { IconName } from "../../lib/icons.constants";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";

  type PanelPropsType = {
    title: string;
    count?: number;
    description?: string;
    descriptionLinks?: TextLinkType[];
    class?: string;
    actions?: Snippet;
    // ! Right after the title: the « ? » of a tip closed in this module (`DismissibleNotice`).
    help?: Snippet;
    fold?: PanelFoldType;
    children?: Snippet;
  };

  let {
    title,
    count,
    description,
    descriptionLinks,
    class: className,
    actions,
    help,
    fold,
    children,
  }: PanelPropsType = $props();

  const shown = $derived(fold?.open ?? true);
</script>

<Card
  class={cn(
    "gap-4 [--card-spacing:--spacing(5)] max-md:[--card-spacing:--spacing(3.5)]",
    !shown && "relative transition-colors hover:bg-accent",
    className,
  )}
>
  <CardHeader class="flex flex-wrap items-center gap-x-3 gap-y-1.5">
    {#if fold}
      <CardTitle class={cn("basis-full text-base font-semibold", shown && "relative")}>
        <button
          class={cn(STRETCHED_BUTTON_CLASSES, "flex w-full items-center gap-2")}
          type="button"
          aria-expanded={shown}
          data-holds={shown ? undefined : fold.holds}
          data-panel-fold
          onclick={fold.toggle}
        >
          {@render heading()}
          <Icon
            name={shown ? IconName.UP : IconName.DOWN}
            size={16}
            class="ml-auto shrink-0 text-muted-foreground"
          />
        </button>
      </CardTitle>
    {:else}
      <CardTitle
        class={cn("flex items-center gap-2 text-base font-semibold", actions && "min-h-7")}
      >
        {@render heading()}
      </CardTitle>
    {/if}
    {@render help?.()}
    {#if actions && shown}
      <CardAction
        class="ml-auto flex max-w-full min-w-0 flex-wrap items-center justify-end gap-2 self-center"
      >
        {@render actions()}
      </CardAction>
    {/if}
    {#if description && shown}
      <CardDescription class="basis-full text-hint">
        <RichText text={description} links={descriptionLinks} />
      </CardDescription>
    {/if}
  </CardHeader>
  {#if children && shown}<CardContent class="flex min-h-0 flex-1 flex-col gap-3">
      {@render children()}
    </CardContent>{/if}
</Card>

{#snippet heading()}
  {title}
  {#if count !== undefined}<Badge text={strong(number(count))} meaning={BadgeMeaning.COUNT} />{/if}
{/snippet}
