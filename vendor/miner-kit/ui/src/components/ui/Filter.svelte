<script lang="ts">
  import type { Snippet } from "svelte";

  import { cn } from "$lib/utils";

  // ! A filter is as wide as what it shows, between a floor and a cap; a search field takes more
  // room. A phone gives each one the whole row.
  type FilterPropsType = { search?: boolean; children: Snippet };

  let { search = false, children }: FilterPropsType = $props();
</script>

<div
  class={cn(
    "min-w-0 max-sm:w-full max-sm:max-w-none",
    search ? "w-full max-w-96" : "w-fit min-w-44 max-w-72",
  )}
  data-filter={search ? "search" : "select"}
>
  {@render children()}
</div>
