<script lang="ts">
  import type { Snippet } from "svelte";

  import { cn } from "$lib/utils";

  type PartsPropsType = { children: Snippet; class?: string };

  let { children, class: className }: PartsPropsType = $props();
</script>

<!-- ! The one line of parts split by « · », each in a `Part`: a wrapped line never starts nor ends on
a separator (parts.css). -->
<span class={cn("parts", className)}><span class="parts-row">{@render children()}</span></span>
