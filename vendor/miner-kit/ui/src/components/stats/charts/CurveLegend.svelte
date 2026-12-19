<script lang="ts">
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { PLATFORM_CURVE_LEGEND } from "../../../platform/stats";
  import Icon from "../../ui/Icon.svelte";

  const ICON_SIZE = 12;
</script>

<ul class="flex flex-wrap items-center gap-x-3 gap-y-1.5 text-tiny text-muted-foreground">
  <li class="flex items-center gap-1.5">
    <span class="h-0.5 w-3.5 rounded-full bg-primary" aria-hidden="true"></span>
    {t.stats_curve_legend_balance()}
  </li>
  {#each PLATFORM_CURVE_LEGEND as entry (entry.marker)}
    <li class="flex items-center gap-1.5">
      <span class={entry.marker.text}><Icon name={entry.marker.icon} size={ICON_SIZE} /></span>
      {entry.label()}
    </li>
  {/each}
</ul>
