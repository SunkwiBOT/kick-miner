<script lang="ts">
  import { isLabelledReason, POINTS_REASONS } from "../../lib/points/points-reasons";
  import type { PointsReason } from "../../lib/bindings/PointsReason";
  import Badge from "./Badge.svelte";
  import SupportBadge from "./SupportBadge.svelte";

  type PointsReasonBadgePropsType = { reason: PointsReason };

  let { reason }: PointsReasonBadgePropsType = $props();
</script>

{#if isLabelledReason(reason)}
  {@const view = POINTS_REASONS[reason]}
  <Badge text={view.label()} meaning={view.meaning} icon={view.icon} hint={view.hint()} />
{:else}
  <SupportBadge />
{/if}
