<script lang="ts">
  import { PLATFORM_FARM_ROWS } from "../../../platform/farm";
  import type { FarmRowKind } from "../../../lib/bindings/FarmRowKind";
  import type { FarmRowType } from "../../../lib/bindings/FarmRowType";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import BetaBadge from "../../ui/BetaBadge.svelte";
  import Icon from "../../ui/Icon.svelte";
  import SortableList from "../../ui/SortableList.svelte";
  import Toggle from "../../ui/Toggle.svelte";

  type MiningOrderListPropsType = {
    order: FarmRowType[];
    onchange: (order: FarmRowType[]) => void;
  };

  let { order, onchange }: MiningOrderListPropsType = $props();

  const toggle = (kind: FarmRowKind, enabled: boolean): void => {
    onchange(order.map((lane) => (lane.kind === kind ? { ...lane, enabled } : lane)));
  };
</script>

<SortableList
  items={order}
  key={(lane) => lane.kind}
  name={(lane) => PLATFORM_FARM_ROWS[lane.kind].label()}
  empty=""
  upLabel={t.common_up()}
  downLabel={t.common_down()}
  onreorder={(list) => onchange(list)}
>
  {#snippet row(lane)}
    <Icon
      name={PLATFORM_FARM_ROWS[lane.kind].icon}
      size={18}
      class={lane.enabled ? "text-link" : "text-muted-foreground"}
    />
    <span class="flex min-w-0 flex-col gap-0.5">
      <span
        class={lane.enabled
          ? "text-sm font-semibold"
          : "text-sm font-semibold text-muted-foreground"}
      >
        {PLATFORM_FARM_ROWS[lane.kind].label()}{#if PLATFORM_FARM_ROWS[lane.kind].beta}<span
            class="ms-1.5 align-middle"
          >
            <BetaBadge />
          </span>{/if}
      </span>
      <span class="text-xs text-muted-foreground">{PLATFORM_FARM_ROWS[lane.kind].hint()}</span>
    </span>
  {/snippet}
  {#snippet actions(lane)}
    <span class="mr-1.5 flex items-center">
      <Toggle
        checked={lane.enabled}
        disabled={false}
        label={t.farm_row_switch({ row: PLATFORM_FARM_ROWS[lane.kind].label() })}
        onchange={(value) => toggle(lane.kind, value)}
      />
    </span>
  {/snippet}
</SortableList>
