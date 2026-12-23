<script lang="ts">
  import type { LiveTextType, TextCategoryType, TextLinkType } from "../../lib/text.utils";
  import LiveText from "./LiveText.svelte";
  import Part from "./Part.svelte";
  import Parts from "./Parts.svelte";
  import RichText from "./RichText.svelte";

  // ! `live` closes the line: a text that changes keeps the room of its longest form, which would
  // read as a hole before the next « · ».
  type DetailLinePropsType = {
    parts: string[];
    live?: LiveTextType;
    links?: TextLinkType[];
    categories: TextCategoryType[];
  };

  let { parts, live, links = [], categories }: DetailLinePropsType = $props();

  const shown = $derived(parts.filter(Boolean));
</script>

<Parts class="text-xs text-muted-foreground">
  {#each shown as part, index (index)}<Part>
      <RichText text={part} {links} {categories} />
    </Part>{/each}{#if live}<Part><LiveText {live} /></Part>{/if}
</Parts>
