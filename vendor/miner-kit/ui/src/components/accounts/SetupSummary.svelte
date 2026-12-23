<script lang="ts">
  import { accountName } from "../../lib/accounts/account-name";
  import { farmSwitches, farmsCampaigns, farmsPoints } from "../../lib/accounts/farm-switches";
  import { PLATFORM_FARM_ROWS } from "../../platform/farm";
  import type { AccountSettingsType } from "../../lib/bindings/AccountSettingsType";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { FarmRowType } from "../../lib/bindings/FarmRowType";
  import type { StreamerSettingsType } from "../../lib/bindings/StreamerSettingsType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import Meta from "../ui/Meta.svelte";
  import MetaList from "../ui/MetaList.svelte";
  import { MetaLayout } from "../ui/ui.constants";

  // ! `settings`: the picked master switches, on the settings the wizard starts from.
  type SetupSummaryPropsType = {
    source: AccountSnapshotType | null;
    settings: AccountSettingsType;
    farmRows: FarmRowType[];
    autoClaim: boolean;
    streamers: StreamerSettingsType[];
  };

  let { source, settings, farmRows, autoClaim, streamers }: SetupSummaryPropsType = $props();

  const farmed = $derived(
    farmRows.filter((row) => row.enabled).map((row) => PLATFORM_FARM_ROWS[row.kind].label()),
  );
</script>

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
    {#each farmSwitches() as farmSwitch (farmSwitch.key)}
      <Meta
        label={farmSwitch.label()}
        value={farmSwitch.on(settings) ? t.common_yes() : t.common_no()}
        layout={MetaLayout.ROW}
        mono={false}
      />
    {/each}
    {#if farmsCampaigns(settings)}
      <Meta
        label={t.farm_order_title()}
        value={farmed.length > 0 ? farmed.join(", ") : t.farm_order_none()}
        layout={MetaLayout.ROW}
        mono={false}
      />
      <Meta
        label={t.account_drops_auto_claim()}
        value={autoClaim ? t.common_yes() : t.common_no()}
        layout={MetaLayout.ROW}
        mono={false}
      />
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
