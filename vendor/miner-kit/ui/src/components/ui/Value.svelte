<script lang="ts">
  // ! A value shown on its own, out of a sentence (a rank, a time, a size, a count): bold like a
  // value in a sentence (`strong`), its weight following the text around it.
  import { VALUE_CLASSES } from "./ui.constants";

  type ValuePropsType = { text: string | number };

  let { text }: ValuePropsType = $props();
</script>

<strong class={VALUE_CLASSES}>{text}</strong>
