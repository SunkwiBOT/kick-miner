<script lang="ts">
  import type { Snippet } from "svelte";

  import { cn } from "$lib/utils";

  // ! What a switch rules: kept while it is off, and shown so, dimmed and out of reach.
  type SwitchedPartPropsType = { on: boolean; class?: string; children: Snippet };

  let { on, class: className, children }: SwitchedPartPropsType = $props();
</script>

<div class={cn(!on && "opacity-70", className)} inert={!on} data-switched={on ? "on" : "off"}>
  {@render children()}
</div>
