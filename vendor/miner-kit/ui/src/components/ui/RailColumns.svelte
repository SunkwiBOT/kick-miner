<script lang="ts" module>
  import type { Snippet } from "svelte";

  export type RailColumnType = { key: string; panel: Snippet };
</script>

<script lang="ts">
  // ! A wide main column beside one or more narrower rails: each rail keeps the same width whether
  // it shares one stacked column with the others (a merely wide page) or gets its own (a very wide
  // one), so none of them reads narrower than another depending on how many share the row.
  type RailColumnsPropsType = {
    main: Snippet;
    rails: RailColumnType[];
    railWidth?: string;
  };

  let { main, rails, railWidth = "minmax(26rem,32rem)" }: RailColumnsPropsType = $props();
</script>

<div class="@container">
  <div
    class="rail-columns grid items-start gap-5"
    style:--rail-width={railWidth}
    style:--rail-count={rails.length}
    data-rail-columns
  >
    <div class="flex min-w-0 flex-col gap-5">{@render main()}</div>
    <div class="rail-group flex min-w-0 flex-col gap-5">
      {#each rails as rail (rail.key)}
        <div class="flex min-w-0 flex-col gap-5">{@render rail.panel()}</div>
      {/each}
    </div>
  </div>
</div>

<style>
  /* ! Narrow: one column, the rails stacked under the main one by the normal document flow. */
  .rail-columns {
    grid-template-columns: minmax(0, 1fr);
  }

  /* ! Wide enough for two columns: the main one capped so its rows never stretch to the page's
     whole width, the rails sharing the other column, still stacked among themselves. */
  @container (min-width: 64rem) {
    .rail-columns {
      grid-template-columns: minmax(28rem, 46rem) var(--rail-width);
    }
  }

  /* ! Wide enough for each rail to afford its own column: every rail becomes one, at the same
     width it had while sharing the rail column. */
  @container (min-width: 96rem) {
    .rail-columns {
      grid-template-columns: minmax(28rem, 46rem) repeat(var(--rail-count), var(--rail-width));
    }

    .rail-group {
      display: contents;
    }
  }
</style>
