<script lang="ts">
  import { cn } from "$lib/utils";
  import type { LiveTextType } from "../../lib/text.utils";
  import RichText from "./RichText.svelte";

  type LiveTextPropsType = { live: LiveTextType; class?: string };

  let { live, class: className }: LiveTextPropsType = $props();
</script>

<span class={cn("inline-grid min-w-0 tabular-nums", className)}>
  <span class="col-start-1 row-start-1"><RichText text={live.text} /></span>
  {#each live.widest as text (text)}
    <span class="invisible col-start-1 row-start-1" aria-hidden="true"><RichText {text} /></span>
  {/each}
</span>
