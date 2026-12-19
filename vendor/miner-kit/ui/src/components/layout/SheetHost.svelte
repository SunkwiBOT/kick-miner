<script lang="ts">
  import type { CampaignType } from "../../lib/bindings/CampaignType";
  import { campaignOf, knownCampaign } from "../../lib/catalogue/catalogue.svelte";
  import { account, app } from "../../lib/state/app.svelte";
  import CampaignDialog from "../catalogue/CampaignDialog.svelte";
  import { PLATFORM_SHEETS } from "../../platform/page-views";

  // ! A sheet keeps no frozen copy: a campaign gone from the data closes the dialog on its own.
  const liveCampaign = $derived.by((): CampaignType | null => {
    const sheet = app.campaignSheet;

    if (!sheet) {
      return null;
    }

    const owner = account(sheet.accountId);

    return (
      (owner && campaignOf(owner, sheet.key)) ??
      knownCampaign(app.snapshot?.accounts ?? [], sheet.key) ??
      null
    );
  });
</script>

{#each PLATFORM_SHEETS as PlatformSheet, index (index)}<PlatformSheet />{/each}
<CampaignDialog
  campaign={liveCampaign}
  sheet={app.campaignSheet}
  onclose={() => (app.campaignSheet = null)}
/>
