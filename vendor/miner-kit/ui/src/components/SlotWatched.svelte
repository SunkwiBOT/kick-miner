<script lang="ts">
  import type { SlotViewType } from "../lib/bindings/SlotViewType";
  import { t } from "../lib/i18n/i18n.svelte";
  import { strong } from "../lib/text.utils";
  import { formatClock } from "../lib/time/time.utils";
  import { slotLastMinute, slotSegments } from "../platform/accounts";
  import LiveText from "./ui/LiveText.svelte";
  import Part from "./ui/Part.svelte";
  import Parts from "./ui/Parts.svelte";
  import RichText from "./ui/RichText.svelte";

  // ! Since when a slot's stream is watched, and what the platform adds about its last minutes.
  type SlotWatchedPropsType = { slot: SlotViewType };

  let { slot }: SlotWatchedPropsType = $props();

  const lastMinute = $derived(slotLastMinute(slot));
  const segments = $derived(slotSegments(slot));
</script>

<Parts class="text-xs text-muted-foreground">
  <Part>
    <RichText text={t.dashboard_watching_since({ sinceTime: strong(formatClock(slot.since)) })} />
  </Part>{#if lastMinute}<Part><LiveText live={lastMinute} /></Part>{/if}{#if segments}<Part>
      <LiveText live={segments} />
    </Part>{/if}
</Parts>
