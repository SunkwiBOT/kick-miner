<script lang="ts">
  import type { Snippet } from "svelte";

  // ! One toolbar row: the filters, then the tabs, on the left, the actions on the right. Once the
  // row is full, the tabs and the actions wrap together onto the next one, still left and right,
  // the tabs scrolling rather than pushing the actions down. A phone gives the tabs and each action
  // the whole row, its label never cut.
  type FilterBarPropsType = { filters: Snippet; tabs?: Snippet; actions?: Snippet };

  let { filters, tabs, actions }: FilterBarPropsType = $props();
</script>

<div class="flex w-full flex-wrap items-center gap-2.5" data-filter-bar>
  {@render filters()}
  {#if tabs || actions}
    <div class="flex min-w-0 grow items-center gap-2.5 max-sm:flex-wrap" data-filter-end>
      {#if tabs}<div class="min-w-0 shrink max-sm:w-full">{@render tabs()}</div>{/if}
      {#if actions}
        <div
          class="ml-auto flex shrink-0 items-center justify-end gap-2 max-sm:w-full max-sm:flex-col max-sm:items-stretch max-sm:[&_[data-slot=button]]:w-full"
          data-filter-actions
        >
          {@render actions()}
        </div>
      {/if}
    </div>
  {/if}
</div>
