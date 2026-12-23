<script lang="ts">
  import { cn } from "$lib/utils";
  import {
    moveFarmRow,
    setFarmRowOn,
    setFarmSwitch,
    setFarmRowPinnedOnly,
    setFarmSort,
  } from "../../../lib/accounts/farm-edits";
  import { farmRowPaused, type FarmRowViewType } from "../../../lib/accounts/farm.utils";
  import { campaignSwitches } from "../../../lib/accounts/farm-switches";
  import { PLATFORM_FARM_ROWS } from "../../../platform/farm";
  import { PLATFORM_FARM_ROW_EXTRAS } from "../../../platform/farm-extras";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import type { FarmRowType } from "../../../lib/bindings/FarmRowType";
  import { FarmSort } from "../../../lib/bindings/FarmSort";
  import { number } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { strong } from "../../../lib/text.utils";
  import { BadgeMeaning } from "../../../lib/badge-meanings.constants";
  import Badge from "../../ui/Badge.svelte";
  import BetaBadge from "../../ui/BetaBadge.svelte";
  import Icon from "../../ui/Icon.svelte";
  import Panel from "../../ui/Panel.svelte";
  import RichText from "../../ui/RichText.svelte";
  import Select from "../../ui/Select.svelte";
  import Setting from "../../ui/Setting.svelte";
  import SortableList from "../../ui/SortableList.svelte";
  import TextButton from "../../ui/TextButton.svelte";
  import Toggle from "../../ui/Toggle.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import { IconName } from "../../../lib/icons.constants";
  import { MenuAlign } from "../../ui/menu.constants";

  type FarmPriorityListPropsType = { account: AccountSnapshotType };

  let { account }: FarmPriorityListPropsType = $props();

  const farm = $derived(account.settings.farm);

  const SORTS = $derived([
    {
      value: FarmSort.ENDING_SOONEST,
      label: t.farm_sort_ending_soonest(),
      description: t.farm_sort_ending_soonest_hint(),
    },
    {
      value: FarmSort.LOWEST_REMAINING,
      label: t.farm_sort_lowest_remaining(),
      description: t.farm_sort_lowest_remaining_hint(),
    },
  ]);

  // ! A row every master it depends on stops is disabled whole, its switch too; its grip and
  // arrows still move it, and it keeps its own state for when a master comes back on.
  const paused = (view: FarmRowViewType): boolean => farmRowPaused(view, farm.masters);

  const choiceLabel = (view: FarmRowViewType, pinnedOnly: boolean): string =>
    view.pinned ? (pinnedOnly ? view.pinned.only() : view.pinned.all()) : "";
</script>

<Panel title={t.farm_order_title()} description={t.farm_order_hint()}>
  <!-- ! The two fixed ends of the list sit outside its rows, each across the whole width: the
       campaigns placed by hand always first, « Then, sort by » always last. -->
  <div class="flex flex-col gap-3" data-farm-list={account.id}>
    <div class="flex flex-col divide-y rounded-lg border px-3" data-farm-masters>
      {#each campaignSwitches() as master (master.key)}
        <div data-farm-master={master.key}>
          <Setting
            title={master.label()}
            description={master.hint()}
            checked={master.on(account.settings)}
            disabled={false}
            onchange={(on) => void setFarmSwitch(account, master, on)}
          />
        </div>
      {/each}
    </div>
    <div
      class="flex flex-col gap-1 rounded-lg border bg-muted/40 px-3 py-2.5"
      data-farm-row="PLACED"
    >
      <span class="font-semibold">{t.farm_placed_title()}</span>
      <span class="text-hint text-muted-foreground">
        <RichText
          text={t.farm_placed_hint({
            order: strong(t.queue_title()),
            count: strong(number(farm.campaign_order.length)),
          })}
        />
      </span>
    </div>
    <div
      class="flex flex-col gap-1 rounded-lg border bg-muted/40 px-3 py-2.5"
      data-farm-row="PINNED"
    >
      <span class="flex items-center gap-1.5 font-semibold">
        {t.farm_pins_title()}
        <Badge
          text={strong(number(farm.pinned_campaign_ids.length))}
          meaning={BadgeMeaning.COUNT}
        />
      </span>
      <span class="text-hint text-muted-foreground"><RichText text={t.pin_rule()} /></span>
    </div>
    <SortableList
      items={farm.rows}
      key={(row: FarmRowType) => row.kind}
      name={(row: FarmRowType) => PLATFORM_FARM_ROWS[row.kind].label()}
      empty=""
      upLabel={t.common_up()}
      downLabel={t.common_down()}
      onreorder={(rows, moved) => void moveFarmRow(account, rows, moved)}
    >
      {#snippet row(row)}
        {@const view = PLATFORM_FARM_ROWS[row.kind]}
        {@const stopped = paused(view)}
        {@const unavailable = view.unavailable?.(account) ?? null}
        <span
          class={cn(
            "flex size-8 shrink-0 items-center justify-center rounded-md bg-primary/10 text-link",
            stopped && "opacity-50",
          )}
        >
          <Icon name={view.icon} size={16} />
        </span>
        <div
          class={cn(
            "flex min-w-0 flex-1 flex-col gap-1",
            stopped ? "opacity-50" : (!row.enabled || unavailable) && "opacity-70",
          )}
          inert={stopped}
          data-farm-row={row.kind}
          data-paused={stopped ? "" : undefined}
        >
          <span class="flex flex-wrap items-center gap-1.5 font-semibold">
            {view.label()}
            {#if view.beta}<BetaBadge />{/if}
            <!-- ! Why the row is off, a sentence read whole: it wraps, never cut. -->
            {#if unavailable}
              <Badge text={unavailable} meaning={BadgeMeaning.OFF} icon={view.icon} wraps={true} />
            {/if}
          </span>
          <span class="text-hint text-muted-foreground"><RichText text={view.hint()} /></span>
          {#if view.detail}
            <span class="text-hint text-muted-foreground">
              <RichText text={view.detail(account)} />
            </span>
          {/if}
          {#if PLATFORM_FARM_ROW_EXTRAS[row.kind]}
            {@const Extra = PLATFORM_FARM_ROW_EXTRAS[row.kind]}
            <Extra {account} />
          {/if}
          {#if view.goto}
            <span class="self-start">
              <TextButton
                label={view.goto.label()}
                icon={IconName.ARROW_RIGHT}
                variant={ButtonVariant.OUTLINE}
                size={ButtonSize.SM}
                type={ButtonType.BUTTON}
                disabled={false}
                onclick={() => view.goto?.open(account)}
              />
            </span>
          {/if}
          {#if view.pinned}
            {@const choice = view.pinned}
            <span
              class="flex flex-wrap items-center gap-2 pt-0.5 text-hint"
              data-pinned-only={row.kind}
            >
              <Select
                value={row.pinned_only ? "PINNED" : "ALL"}
                label={t.farm_pinned_choice({ row: view.label() })}
                align={MenuAlign.LEFT}
                onchange={(value) =>
                  void setFarmRowPinnedOnly(
                    account,
                    row.kind,
                    value === "PINNED",
                    choiceLabel(view, value === "PINNED"),
                  )}
                options={[
                  { value: "ALL", label: choice.all() },
                  { value: "PINNED", label: choice.only(), description: choice.onlyHint(farm) },
                ]}
              />
            </span>
          {/if}
        </div>
      {/snippet}
      {#snippet actions(row)}
        {@const view = PLATFORM_FARM_ROWS[row.kind]}
        {@const unavailable = view.unavailable?.(account) ?? null}
        <Toggle
          checked={row.enabled && unavailable === null}
          disabled={paused(view) || unavailable !== null}
          label={t.farm_row_switch({ row: view.label() })}
          onchange={(on) => void setFarmRowOn(account, row.kind, on)}
        />
      {/snippet}
    </SortableList>
    <div
      class="flex flex-col gap-1.5 rounded-lg border bg-muted/40 px-3 py-2.5"
      data-farm-row="SORT"
    >
      <span class="font-semibold">{t.farm_sort_title()}</span>
      <span class="text-hint text-muted-foreground">{t.farm_sort_hint()}</span>
      <span>
        <Select
          value={farm.sort}
          label={t.farm_sort_title()}
          align={MenuAlign.LEFT}
          onchange={(sort) =>
            void setFarmSort(
              account,
              sort,
              t.farm_sort_title(),
              SORTS.find((option) => option.value === sort)?.label ?? "",
            )}
          options={SORTS}
        />
      </span>
    </div>
  </div>
</Panel>
