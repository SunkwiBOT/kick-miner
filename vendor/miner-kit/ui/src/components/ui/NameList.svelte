<script lang="ts">
  import type { Snippet } from "svelte";
  import type { Attachment } from "svelte/attachments";

  import { cn } from "$lib/utils";
  import { NameListKind } from "./link.constants";

  type NameListPropsType = {
    kind: NameListKind.WRAP | NameListKind.COLUMN;
    class?: string;
    children: Snippet;
    [attachment: symbol]: Attachment<HTMLUListElement>;
  };

  let { kind, class: className, children, ...attachments }: NameListPropsType = $props();
</script>

<ul
  class={cn("flex", kind === NameListKind.WRAP ? "flex-wrap" : "flex-col", className)}
  {...attachments}
>
  {@render children()}
</ul>
