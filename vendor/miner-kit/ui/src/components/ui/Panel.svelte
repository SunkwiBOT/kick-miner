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
  import { strong } from "../../lib/text.utils";
  import Badge from "./Badge.svelte";
  import RichText from "./RichText.svelte";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";

  type PanelPropsType = {
    title: string;
    count?: number;
    description?: string;
    class?: string;
    actions?: Snippet;
    // ! Right after the title: the « ? » of a tip closed in this module (`DismissibleNotice`).
    help?: Snippet;
    children?: Snippet;
  };

  let {
    title,
    count,
    description,
    class: className,
    actions,
    help,
    children,
  }: PanelPropsType = $props();
</script>

<Card
  class={cn(
    "gap-4 [--card-spacing:--spacing(5)] max-md:[--card-spacing:--spacing(3.5)]",
    className,
  )}
>
  <CardHeader class="flex flex-wrap items-center gap-x-3 gap-y-1.5">
    <CardTitle class={cn("flex items-center gap-2 text-base font-semibold", actions && "min-h-7")}>
      {title}
      {#if count !== undefined}<Badge
          text={strong(number(count))}
          meaning={BadgeMeaning.COUNT}
        />{/if}
    </CardTitle>
    {@render help?.()}
    {#if actions}
      <CardAction
        class="ml-auto flex max-w-full min-w-0 flex-wrap items-center justify-end gap-2 self-center"
      >
        {@render actions()}
      </CardAction>
    {/if}
    {#if description}
      <CardDescription class="basis-full text-hint">
        <RichText text={description} />
      </CardDescription>
    {/if}
  </CardHeader>
  {#if children}<CardContent class="flex min-h-0 flex-1 flex-col gap-3">
      {@render children()}
    </CardContent>{/if}
</Card>
