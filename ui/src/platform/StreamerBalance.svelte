<script lang="ts">
  import type { StreamerViewType } from "../lib/bindings/StreamerViewType";
  import PointsBalance from "../components/ui/PointsBalance.svelte";
  import type { BalanceAlign } from "../components/ui/ui.constants";

  type StreamerBalancePropsType = { view: StreamerViewType; align: BalanceAlign };

  let { view, align }: StreamerBalancePropsType = $props();
</script>

<!-- ! Kick keeps no watch streak and no bonus time: the balance alone. -->
<PointsBalance
  login={view.login}
  balance={view.points.balance}
  earned={view.points.earned_session}
  {align}
/>
