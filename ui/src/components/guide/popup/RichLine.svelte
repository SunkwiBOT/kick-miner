<script lang="ts">
  import type { Snippet } from "svelte";

  import { RichPartKind, richParts } from "../../../../../miner-connect/rich-text";
  import { VALUE_CLASSES } from "../../ui/ui.constants";

  // ! One sentence of the popup's drawing: its bold parts, and the miner's name drawn by `miner`.
  // No space inside `<strong>`: a quotation mark stays on the line of the name it quotes.
  type RichLinePropsType = { sentence: string; minerName: string; miner: Snippet };

  let { sentence, minerName, miner }: RichLinePropsType = $props();
</script>

{#each richParts(sentence, minerName) as part, index (index)}{#if part.kind === RichPartKind.STRONG}<strong
      class={VALUE_CLASSES}
    >
      {part.text}
    </strong>{:else if part.kind === RichPartKind.MINER}{@render miner()}{:else}{part.text}{/if}{/each}
