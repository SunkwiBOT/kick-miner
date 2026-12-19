<script lang="ts">
  import {
    isLabelledReason,
    POINTS_REASON_HINTS,
    POINTS_REASON_ICONS,
    POINTS_REASON_LABELS,
    POINTS_REASON_MEANINGS,
  } from "../../lib/accounts/accounts.utils";
  import type { PointsReason } from "../../lib/bindings/PointsReason";
  import Badge from "./Badge.svelte";
  import SupportBadge from "./SupportBadge.svelte";

  type PointsReasonBadgePropsType = { reason: PointsReason };

  let { reason }: PointsReasonBadgePropsType = $props();
</script>

{#if isLabelledReason(reason)}
  <Badge
    text={POINTS_REASON_LABELS[reason]()}
    meaning={POINTS_REASON_MEANINGS[reason]}
    icon={POINTS_REASON_ICONS[reason]}
    hint={POINTS_REASON_HINTS[reason]()}
  />
{:else}
  <SupportBadge />
{/if}
