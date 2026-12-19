<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLAttributes } from "svelte/elements";

  import { cn } from "$lib/utils";

  type PartPropsType = HTMLAttributes<HTMLSpanElement> & { children: Snippet };

  let { children, class: className, ...rest }: PartPropsType = $props();
</script>

<span {...rest} class={cn("part", className)}>{@render children()}</span>
