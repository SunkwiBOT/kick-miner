<script lang="ts" generics="T">
  import { cn } from "$lib/utils";
  import Icon from "./Icon.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { t } from "../../lib/i18n/i18n.svelte";
  import type { Sortable } from "./sortable.svelte";

  // ! An item's grip: dragged by mouse, finger or keyboard; a tap, Enter or a digit opens the
  // number mode, where the active item's grip is the field its position is typed in and every
  // other one a button showing its own.
  type SortableGripPropsType = {
    sortable: Sortable<T>;
    id: string;
    index: number;
  };

  let { sortable, id, index }: SortableGripPropsType = $props();

  const name = $derived(sortable.nameOf(id));
  const span = $derived(sortable.span);
</script>

{#if sortable.numbering && sortable.active === id}
  <input
    class={cn(
      "relative z-10 size-7 shrink-0 rounded-md border border-primary/70 bg-popover px-0 text-center text-sm tabular-nums shadow-sm ring-primary/30 outline-none focus:ring-[3px]",
      sortable.invalid === id && "border-destructive text-destructive ring-destructive/30",
      sortable.texts[id] !== undefined && sortable.invalid !== id && "border-dashed",
    )}
    type="text"
    inputmode="numeric"
    autocomplete="off"
    maxlength={String(sortable.count()).length}
    data-sortable-input={id}
    value={sortable.texts[id] ?? String(index + 1)}
    aria-label={t.reorder_position_input({ name, from: span?.[0] ?? 1, to: span?.[1] ?? 1 })}
    aria-invalid={sortable.invalid === id}
    oninput={(event) => {
      const digits = event.currentTarget.value.replace(/\D/g, "");

      event.currentTarget.value = digits;
      sortable.type(id, digits);
    }}
    onkeydown={(event) => sortable.inputKey(event, id)}
  />
{:else if sortable.numbering}
  <button
    type="button"
    class="relative z-10 inline-flex size-7 shrink-0 items-center justify-center rounded-md border bg-popover text-xs text-foreground tabular-nums shadow-sm transition-colors hover:border-primary/60 hover:bg-accent"
    data-sortable-chip={id}
    aria-label={t.reorder_position_change({ name, position: index + 1 })}
    onclick={() => sortable.open(id)}
    onkeydown={(event) => sortable.chipKey(event, id)}
  >
    {index + 1}
  </button>
{:else}
  <span
    class="relative z-10 inline-flex size-7 shrink-0 cursor-grab touch-none items-center justify-center rounded-sm text-link transition-colors outline-none hover:bg-accent hover:text-link-hover focus-visible:ring-[3px] focus-visible:ring-ring/50 active:cursor-grabbing"
    role="button"
    tabindex="0"
    data-sortable-grip={id}
    aria-label={t.reorder_grip({ name, position: index + 1, count: sortable.count() })}
    aria-keyshortcuts="Space Enter"
    {@attach sortable.handle}
    onpointerup={() => sortable.tap(id)}
    onkeydown={(event) => sortable.gripKey(event, id)}
  >
    <Icon name={IconName.GRIP} size={18} class="[stroke-width:3.25]" />
  </span>
{/if}
