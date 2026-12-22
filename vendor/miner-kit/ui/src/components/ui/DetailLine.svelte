<script lang="ts">
  import type { LiveTextType, TextCategoryType, TextLinkType } from "../../lib/text.utils";
  import LiveText from "./LiveText.svelte";
  import Part from "./Part.svelte";
  import Parts from "./Parts.svelte";
  import RichText from "./RichText.svelte";

  type DetailLinePropsType = {
    parts: (string | LiveTextType)[];
    links?: TextLinkType[];
    categories: TextCategoryType[];
  };

  let { parts, links = [], categories }: DetailLinePropsType = $props();

  const shown = $derived(parts.filter(Boolean));
</script>

<Parts class="text-xs text-muted-foreground">
  {#each shown as part, index (index)}<Part>
      {#if typeof part === "string"}<RichText text={part} {links} {categories} />{:else}<LiveText
          live={part}
        />{/if}
    </Part>{/each}
</Parts>
