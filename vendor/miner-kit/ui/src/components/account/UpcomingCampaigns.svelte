<script lang="ts">
  import { queueStateView } from "../../lib/accounts/campaign-states.utils";
  import { queuedView } from "../../lib/accounts/drops.utils";
  import { campaignDates, queueWhy } from "../../lib/accounts/why.utils";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { QueueItemType } from "../../lib/bindings/QueueItemType";
  import { campaignOf } from "../../lib/catalogue/catalogue.svelte";
  import {
    campaignArtUrl,
    campaignHeading,
    campaignSubtitle,
  } from "../../lib/catalogue/campaign.utils";
  import { BoxArtSize } from "../../lib/format.constants";
  import { boxArt, number } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { openCampaignSheet } from "../../lib/state/sheets";
  import { ticker } from "../../lib/state/ticker.svelte";
  import { nameText } from "../../lib/text.utils";
  import List from "../ui/List.svelte";
  import ListRow from "../ui/ListRow.svelte";
  import RichText from "../ui/RichText.svelte";
  import Thumb from "../ui/Thumb.svelte";
  import { PictureKind, ThumbSize } from "../ui/picture.constants";
  import { QUEUE_PREVIEW } from "./account.constants";
  import WhyBadge from "./WhyBadge.svelte";

  // ! What comes next for the Drop's place: the queued campaigns, each with its « Why? » and its
  // dates; the one farmed now is the place's own « Now », never listed here.
  type UpcomingCampaignsPropsType = {
    account: AccountSnapshotType;
    items: QueueItemType[];
    empty: string;
  };

  let { account, items, empty }: UpcomingCampaignsPropsType = $props();
</script>

{#if items.length > 0}
  <List>
    {#each items.slice(0, QUEUE_PREVIEW) as item, index (item.campaign_id)}
      {@const campaign = campaignOf(account, item.campaign_id)}
      {@const queued = queuedView(item)}
      {@const why = queueWhy(item, queueStateView(account, item, ticker.now))}
      <ListRow
        title={campaign ? campaignHeading(campaign) : queued.heading}
        details={[nameText(campaign ? campaignSubtitle(campaign) : queued.subtitle)]}
        onopen={campaign ? () => openCampaignSheet(campaign, account.id) : undefined}
        muted={false}
      >
        {#snippet lead()}
          <span
            class="w-4 shrink-0 text-right text-xs text-muted-foreground tabular-nums"
            data-row-rank={index + 1}
          >
            {number(index + 1)}
          </span>
          <Thumb
            src={boxArt(campaign ? campaignArtUrl(campaign) : queued.art, BoxArtSize.ROW)}
            kind={PictureKind.BOX_ART}
            size={ThumbSize.LG}
            fallback={{ name: campaign ? campaign.category.name : queued.heading }}
          />
        {/snippet}
        {#snippet badges()}
          <WhyBadge title={t.overview_why_campaign()} reasons={why.reasons} delays={why.delays} />
        {/snippet}
        {#snippet below()}
          {#if campaign}
            <span class="text-xs text-muted-foreground" data-campaign-dates>
              <RichText text={campaignDates(campaign.starts_at, campaign.ends_at)} />
            </span>
          {/if}
        {/snippet}
      </ListRow>
    {/each}
  </List>
{:else}
  <p class="text-hint text-muted-foreground" data-upcoming-empty><RichText text={empty} /></p>
{/if}
