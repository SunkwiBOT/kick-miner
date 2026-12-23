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

  // ! Since when a slot's stream is watched, and what the platform adds about its last minutes. A
  // live text keeps the room of its longest form, so no « · » ever follows one: the segments
  // stand apart.
  type SlotWatchedPropsType = { slot: SlotViewType };

  let { slot }: SlotWatchedPropsType = $props();

  const lastMinute = $derived(slotLastMinute(slot));
  const segments = $derived(slotSegments(slot));
</script>

<span class="flex min-w-0 flex-wrap gap-x-4 text-xs text-muted-foreground">
  <Parts>
    <Part>
      <RichText text={t.dashboard_watching_since({ sinceTime: strong(formatClock(slot.since)) })} />
    </Part>{#if lastMinute}<Part><LiveText live={lastMinute} /></Part>{/if}
  </Parts>
  {#if segments}<LiveText live={segments} />{/if}
</span>
