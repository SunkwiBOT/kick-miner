<script lang="ts" generics="T">
  import type { Snippet } from "svelte";
  import type { HTMLAttributes } from "svelte/elements";

  import { cn } from "$lib/utils";
  import { edgeFade } from "./edge-fade.utils";
  import { ListWindow } from "./list-window.svelte";
  import { ListSize } from "./virtual-list.constants";

  // ! A long list (`ListWindow`): in its own box or at its whole height by `size`, only its rows
  // near the view drawn. `grid`: as many columns of at least `min` px as the width holds, `gap` px
  // apart, each row of the grid one row of the list. Other attributes go to the list's element.
  type VirtualListPropsType = Omit<HTMLAttributes<HTMLElement>, "class"> & {
    items: readonly T[];
    key: (item: T) => string;
    grid?: { min: number; gap: number };
    estimate: number;
    size?: ListSize;
    tag?: "div" | "ul";
    class?: string;
    item: Snippet<[T, number]>;
  };

  let {
    items,
    key,
    grid,
    estimate,
    size = ListSize.BOX,
    tag = "div",
    class: className,
    item,
    ...rest
  }: VirtualListPropsType = $props();

  let width = $state(0);

  const gap = $derived(grid?.gap ?? 0);
  const columns = $derived(
    grid ? Math.max(1, Math.floor((width + grid.gap) / (grid.min + grid.gap))) : 1,
  );

  const list = new ListWindow({
    count: () => items.length,
    columns: () => columns,
    key: (row) => key(items[row * columns]),
    find: (wanted) => items.findIndex((entry) => key(entry) === wanted),
    size: () => size,
    estimate: () => estimate,
    gap: () => gap,
  });

  const rows = $derived(
    Array.from({ length: list.span.end - list.span.start }, (_, offset) => {
      const row = list.span.start + offset;

      return { row, items: items.slice(row * columns, (row + 1) * columns) };
    }),
  );

  // ! The rows regroup when the columns change: their old heights no longer apply.
  $effect(() => {
    void columns;
    list.forget();
  });
</script>

{#snippet rowsOf()}
  {#each rows as row (row.row)}
    {#if grid}
      <div
        class="grid"
        style:grid-template-columns="repeat({columns}, minmax(0, 1fr))"
        style:gap="{gap}px"
      >
        {#each row.items as entry, index (key(entry))}
          {@render item(entry, row.row * columns + index)}
        {/each}
      </div>
    {:else}
      {#each row.items as entry (key(entry))}
        {@render item(entry, row.row)}
      {/each}
    {/if}
  {/each}
{/snippet}

<!-- ! `min-height`: rows leaving before the paddings follow would shrink the scroll for one layout,
     and the browser would clamp the scroll position there for good. -->
{#snippet listOf(own: string | undefined)}
  <svelte:element
    this={tag}
    {...rest}
    bind:clientWidth={width}
    class={cn("m-0 flex list-none flex-col p-0 [overflow-anchor:none]", own)}
    data-more-rows={list.span.end < list.rows ? "" : undefined}
    style:gap="{gap}px"
    style:padding-top="{list.span.before}px"
    style:padding-bottom="{list.span.after}px"
    style:min-height="{list.span.total}px"
    {@attach list.attach}
  >
    {@render rowsOf()}
  </svelte:element>
{/snippet}

<!-- ! Boxed, the box scrolls; the rows' own element inside it keeps the room of the rows not drawn. -->
{#if size === ListSize.BOX}
  <div
    class={cn("overflow-y-auto", className)}
    style:max-height={list.cap === null ? undefined : `${list.cap}px`}
    {@attach edgeFade}
  >
    {@render listOf(undefined)}
  </div>
{:else}
  {@render listOf(className)}
{/if}
