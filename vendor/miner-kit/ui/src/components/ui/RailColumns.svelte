<script lang="ts">
  import type { Snippet } from "svelte";

  // ! A main column that can grow beside a narrower rail; on a page too narrow for both, the rail
  // comes first, never under what grows. With no rail, the main column takes the page.
  type RailColumnsPropsType = { main: Snippet; rail?: Snippet };

  let { main, rail }: RailColumnsPropsType = $props();
</script>

<div class="@container">
  <div
    class={["grid items-start gap-5", rail && "@min-[64rem]:grid-cols-[minmax(28rem,1fr)_26rem]"]}
    data-rail-columns
  >
    <div class="flex min-w-0 flex-col gap-5">{@render main()}</div>
    {#if rail}
      <div class="flex min-w-0 flex-col gap-5 @max-[64rem]:order-first" data-rail>
        {@render rail()}
      </div>
    {/if}
  </div>
</div>
