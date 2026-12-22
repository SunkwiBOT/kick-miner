<script lang="ts">
  import { queueStateView } from "../../lib/accounts/campaign-states.utils";
  import { campaignDates, queueWhy } from "../../lib/accounts/why.utils";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { CampaignType } from "../../lib/bindings/CampaignType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { ticker } from "../../lib/state/ticker.svelte";
  import RichText from "../ui/RichText.svelte";
  import WhyBadge from "./WhyBadge.svelte";

  // ! Under the farmed campaign's name: why it is farmed (its « Why? », while it is queued), then
  // its dates.
  type CampaignNowWhyPropsType = { account: AccountSnapshotType; campaign: CampaignType };

  let { account, campaign }: CampaignNowWhyPropsType = $props();

  const item = $derived(account.queue.find((entry) => entry.campaign_id === campaign.id));
</script>

<span class="flex min-w-0 flex-col gap-1.5" data-now-why>
  <span class="flex flex-wrap items-center gap-x-3 gap-y-1.5">
    {#if item}
      {@const why = queueWhy(item, queueStateView(account, item, ticker.now))}
      <WhyBadge title={t.overview_why_campaign()} reasons={why.reasons} delays={why.delays} />
    {/if}
    <span class="text-xs text-muted-foreground" data-campaign-dates>
      <RichText text={campaignDates(campaign.starts_at, campaign.ends_at)} />
    </span>
  </span>
</span>
