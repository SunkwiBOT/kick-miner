<script lang="ts">
  import { untrack } from "svelte";

  import {
    SINGLE_PRIORITY_ROWS,
    singlePriorityRow,
    slotsModes,
  } from "../../../lib/accounts/slots-mode.utils";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import { SlotPurposeKind } from "../../../lib/bindings/SlotPurposeKind";
  import { SlotsMode } from "../../../lib/bindings/SlotsMode";
  import { moveSinglePriority, setSlotsMode } from "../../../lib/accounts/farm-edits";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { editsOf } from "../../../lib/state/edits.svelte";
  import { Page } from "../../../lib/state/state.constants";
  import ChoiceCards from "../../ui/ChoiceCards.svelte";
  import Panel from "../../ui/Panel.svelte";
  import SortableList from "../../ui/SortableList.svelte";

  type AccountSlotsSectionPropsType = { account: AccountSnapshotType };

  let { account }: AccountSlotsSectionPropsType = $props();

  const edits = editsOf(
    untrack(() => account.id),
    Page.ACCOUNT_SETTINGS,
  );
  const shown = $derived(edits.applied(account.settings));
  const chosen = $derived(slotsModes().find((view) => view.value === shown.slots_mode));
</script>

<Panel title={t.account_slots_title()} description={chosen?.summary()}>
  <div class="flex flex-col gap-2" data-slots-mode>
    <ChoiceCards
      vertical={true}
      value={shown.slots_mode}
      label={t.account_slots_title()}
      onchange={(mode) => {
        const view = slotsModes().find((item) => item.value === mode);

        if (view) {
          void setSlotsMode(account, view);
        }
      }}
      choices={slotsModes().map((view) => ({
        value: view.value,
        title: view.title(),
        description: view.description(),
      }))}
    />
    {#if shown.slots_mode === SlotsMode.SINGLE_CHANNEL}
      <div class="flex flex-col gap-2 pt-2" data-single-priority>
        <span class="text-sm font-semibold">{t.single_priority_title()}</span>
        <span class="text-hint text-muted-foreground">{t.single_priority_hint()}</span>
        <SortableList
          items={shown.single_priority}
          key={(kind) => kind}
          name={(kind) => singlePriorityRow(kind).title()}
          empty=""
          upLabel={t.common_up()}
          downLabel={t.common_down()}
          onreorder={(order, moved) => void moveSinglePriority(account, order, moved)}
        >
          {#snippet row(kind: SlotPurposeKind)}
            {@const view = SINGLE_PRIORITY_ROWS.find((row) => row.value === kind)}
            {@const on = view?.enabled(shown) ?? true}
            <div class={on ? "" : "opacity-60"} data-single-priority-row={kind}>
              <span class="text-sm font-semibold">{view?.title()}</span>
              <p class="text-hint text-muted-foreground">{view?.description()}</p>
            </div>
          {/snippet}
        </SortableList>
      </div>
    {/if}
  </div>
</Panel>
