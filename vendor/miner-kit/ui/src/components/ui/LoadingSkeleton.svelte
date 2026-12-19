<script lang="ts">
  import { Skeleton } from "$lib/components/ui/skeleton";
  import { cn } from "$lib/utils";
  import { t } from "../../lib/i18n/i18n.svelte";

  type LoadingSkeletonPropsType = { rows: number; class?: string };

  let { rows, class: className }: LoadingSkeletonPropsType = $props();

  // ! Rows narrow in turn so the block reads as text, not as a table.
  const ROW_WIDTHS = ["w-1/2", "w-full", "w-5/6", "w-2/3"];
</script>

<!-- ! Content still loading shows its shape, never the word « Loading »: screen readers hear it instead. -->
<div class={cn("flex flex-col gap-3", className)} role="status">
  <span class="sr-only">{t.common_loading()}</span>
  {#each { length: rows }, index (index)}
    <Skeleton class={cn("h-4", ROW_WIDTHS[index % ROW_WIDTHS.length])} aria-hidden="true" />
  {/each}
</div>
