<script lang="ts">
  import type { Snippet } from "svelte";

  import { DialogFooter } from "$lib/components/ui/dialog";

  type DialogActionsPropsType = { children: Snippet };

  let { children }: DialogActionsPropsType = $props();
</script>

<!-- ! However many, the actions stay inside the frame: a phone stacks them full width, the main one on top;
wider, the row wraps onto the next line, the main one still last. -->
<DialogFooter class="m-0 shrink-0 bg-popover px-5 py-3.5 sm:flex-wrap">
  {@render children()}
</DialogFooter>
