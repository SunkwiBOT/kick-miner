<script lang="ts">
  import Badge from "../ui/Badge.svelte";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";

  // ! The time left before a campaign ends: grey, red in its last day. The same badge as the sites'.
  type TimeLeftBadgePropsType = { text: string; urgent: boolean };

  let { text, urgent }: TimeLeftBadgePropsType = $props();
</script>

<Badge
  {text}
  meaning={urgent ? BadgeMeaning.ENDING_SOON : BadgeMeaning.TIME_LEFT}
  class="tabular-nums"
/>
