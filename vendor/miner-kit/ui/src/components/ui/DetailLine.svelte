<script lang="ts">
  import type { TextCategoryType } from "../../lib/text.utils";
  import Part from "./Part.svelte";
  import Parts from "./Parts.svelte";
  import RichText from "./RichText.svelte";

  type DetailLinePropsType = {
    parts: string[];
    categories: TextCategoryType[];
  };

  let { parts, categories }: DetailLinePropsType = $props();

  const shown = $derived(parts.filter(Boolean));
</script>

<Parts class="text-xs text-muted-foreground">
  {#each shown as part, index (index)}<Part><RichText text={part} {categories} /></Part>{/each}
</Parts>
