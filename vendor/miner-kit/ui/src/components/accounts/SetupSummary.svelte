<script lang="ts">
  import { accountName } from "../../lib/accounts/account-name";
  import { dropsSwitches } from "../../lib/accounts/account-switches";
  import { farmSwitches, farmsCampaigns, farmsPoints } from "../../lib/accounts/farm-switches";
  import { farmRowPaused, farmRowTakes } from "../../lib/accounts/farm.utils";
  import { PLATFORM_FARM_SWITCHES } from "../../platform/account-switches";
  import { PLATFORM_FARM_ROWS } from "../../platform/farm";
  import type { AccountSettingsType } from "../../lib/bindings/AccountSettingsType";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { FarmRowType } from "../../lib/bindings/FarmRowType";
  import type { StreamerSettingsType } from "../../lib/bindings/StreamerSettingsType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import Meta from "../ui/Meta.svelte";
  import MetaList from "../ui/MetaList.svelte";
  import { MetaLayout } from "../ui/ui.constants";

  // ! `settings`: the picked switches, on the settings the wizard starts from.
  type SetupSummaryPropsType = {
    source: AccountSnapshotType | null;
    settings: AccountSettingsType;
    farmRows: FarmRowType[];
    streamers: StreamerSettingsType[];
  };

  let { source, settings, farmRows, streamers }: SetupSummaryPropsType = $props();

  const farmed = $derived(
    farmRows
      .filter(
        (row) =>
          farmRowTakes(row) && !farmRowPaused(PLATFORM_FARM_ROWS[row.kind], settings.farm.masters),
      )
      .map((row) => PLATFORM_FARM_ROWS[row.kind].label()),
  );
</script>

{#snippet answer(label: string, on: boolean)}
  <Meta {label} value={on ? t.common_yes() : t.common_no()} layout={MetaLayout.ROW} mono={false} />
{/snippet}

<div class="rounded-lg border px-4 py-2">
  <MetaList>
    {#if source}
      <Meta
        label={t.login_setup_from()}
        value={accountName(source)}
        layout={MetaLayout.ROW}
        mono={false}
      />
    {/if}
    {#each farmSwitches() as { key, label, on } (key)}
      {@render answer(label(), on(settings))}
    {/each}
    {#each PLATFORM_FARM_SWITCHES as { key, title, on } (key)}
      {@render answer(title(), on(settings))}
    {/each}
    {#if farmsCampaigns(settings)}
      <Meta
        label={t.farm_order_title()}
        value={farmed.length > 0 ? farmed.join(", ") : t.farm_order_none()}
        layout={MetaLayout.ROW}
        mono={false}
      />
      {#each dropsSwitches() as { key, title, on } (key)}
        {@render answer(title(), on(settings))}
      {/each}
    {/if}
    {#if farmsPoints(settings)}
      <Meta
        label={t.login_setup_streamers_title()}
        value={String(streamers.length)}
        layout={MetaLayout.ROW}
        mono={false}
      />
    {/if}
  </MetaList>
</div>
