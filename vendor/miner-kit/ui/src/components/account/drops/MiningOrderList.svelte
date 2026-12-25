<script lang="ts">
  import { cn } from "$lib/utils";
  import { PLATFORM_FARM_MASTERS, PLATFORM_FARM_ROWS } from "../../../platform/farm";
  import {
    farmChoiceLabel,
    farmRowChoice,
    FarmRowChoice,
    farmRowPaused,
    rowSwitches,
    type FarmMasterKey,
  } from "../../../lib/accounts/farm.utils";
  import type { FarmMastersType } from "../../../lib/bindings/FarmMastersType";
  import type { FarmRowKind } from "../../../lib/bindings/FarmRowKind";
  import type { FarmRowType } from "../../../lib/bindings/FarmRowType";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { withoutLinks } from "../../../lib/text.utils";
  import BetaBadge from "../../ui/BetaBadge.svelte";
  import OffNote from "../../ui/OffNote.svelte";
  import RichText from "../../ui/RichText.svelte";
  import SortableList from "../../ui/SortableList.svelte";
  import Toggle from "../../ui/Toggle.svelte";
  import { ListSize } from "../../ui/virtual-list.constants";

  type MiningOrderListPropsType = {
    order: FarmRowType[];
    masters: FarmMastersType;
    onchange: (order: FarmRowType[]) => void;
    // ! A switch that is off, named under a row it stops: where to turn it on.
    onmaster: (key: FarmMasterKey) => void;
  };

  let { order, masters, onchange, onmaster }: MiningOrderListPropsType = $props();

  const paused = (kind: FarmRowKind): boolean => farmRowPaused(PLATFORM_FARM_ROWS[kind], masters);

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
  icon={(lane) => ({
    name: PLATFORM_FARM_ROWS[lane.kind].icon,
    muted: paused(lane.kind) || !lane.enabled,
  })}
  size={ListSize.WHOLE}
  onreorder={(list) => onchange(list)}
>
  {#snippet row(lane)}
    {@const view = PLATFORM_FARM_ROWS[lane.kind]}
    {@const stopped = paused(lane.kind)}
    {@const choice = farmRowChoice(lane)}
    <div class="flex min-w-0 flex-1 flex-col items-start gap-1.5">
      <span
        class={cn("flex min-w-0 flex-col gap-0.5", stopped && "opacity-50")}
        inert={stopped}
        data-paused={stopped ? "" : undefined}
      >
        <span class={cn("text-sm font-semibold", !lane.enabled && "text-muted-foreground")}>
          {view.label()}{#if view.beta}<span class="ms-1.5 align-middle"><BetaBadge /></span>{/if}
        </span>
        <span class="text-xs text-muted-foreground">
          <RichText text={withoutLinks(view.hint(), view.links?.("") ?? [])} />
        </span>
        {#if view.pinned && choice !== FarmRowChoice.ALL}
          <span class={cn("text-xs font-medium", !lane.enabled && "opacity-70")} data-row-choice>
            {farmChoiceLabel(view.pinned, choice)}
          </span>
        {/if}
      </span>
      {#if stopped}
        {#each rowSwitches(view, PLATFORM_FARM_MASTERS) as master (master.key)}
          <OffNote setting={master.label()} onopen={() => onmaster(master.key)} />
        {/each}
      {/if}
    </div>
  {/snippet}
  {#snippet actions(lane)}
    <span class="mr-1.5 flex items-center">
      <Toggle
        checked={lane.enabled}
        disabled={paused(lane.kind)}
        label={t.farm_row_switch({ row: PLATFORM_FARM_ROWS[lane.kind].label() })}
        onchange={(value) => toggle(lane.kind, value)}
      />
    </span>
  {/snippet}
</SortableList>
