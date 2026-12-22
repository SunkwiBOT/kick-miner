<script lang="ts">
  import type { CampaignType } from "../../lib/bindings/CampaignType";
  import { campaignArtUrl, campaignEnd } from "../../lib/catalogue/campaign.utils";
  import { campaignChannelsText } from "../../lib/catalogue/campaign-text.utils";
  import { campaignDates } from "../../lib/accounts/why.utils";
  import { categoryArt } from "../../lib/catalogue/categories.utils";
  import { BoxArtSize } from "../../lib/format.constants";
  import { boxArt, number } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { ticker } from "../../lib/state/ticker.svelte";
  import { strong } from "../../lib/text.utils";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import Badge from "../ui/Badge.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import List from "../ui/List.svelte";
  import ListRow from "../ui/ListRow.svelte";
  import Thumb from "../ui/Thumb.svelte";
  import { PictureKind, ThumbSize } from "../ui/picture.constants";

  // ! A stacked calendar row names several campaigns of the same category: picking one opens its
  // own details, the same as a single-campaign row would have opened directly.
  type CampaignChooserDialogPropsType = {
    campaigns: CampaignType[] | null;
    onopen: (campaign: CampaignType) => void;
    onclose: () => void;
  };

  let { campaigns, onopen, onclose }: CampaignChooserDialogPropsType = $props();

  const category = $derived(campaigns?.[0]?.category);
</script>

<!-- ! The title names the category: its box art leads it, as on a campaign's own sheet. -->
{#snippet titleArt()}
  <Thumb
    src={category && boxArt(categoryArt(category.name, category.box_art_url), BoxArtSize.ROW)}
    kind={PictureKind.GAME}
    size={ThumbSize.SM}
    fallback={{ name: category?.name ?? "" }}
  />
{/snippet}

<Dialog
  open={campaigns !== null}
  title={category?.name ?? ""}
  wide={false}
  dismissible={true}
  dirty={false}
  busy={false}
  closeLabel={t.common_close()}
  {onclose}
  lead={category ? titleArt : undefined}
>
  {#if campaigns}
    <List>
      {#each campaigns as campaign (campaign.id)}
        <ListRow
          title={campaign.name}
          details={[
            campaignDates(campaign.starts_at, campaign.ends_at),
            campaignEnd(campaign.ends_at, ticker.now),
            campaignChannelsText(campaign),
          ]}
          onopen={() => onopen(campaign)}
          muted={false}
        >
          {#snippet lead()}
            <!-- ! Every row here shares one category: its own promotional picture (not the
            category's box art, the same for all of them) is what tells them apart. -->
            <Thumb
              src={boxArt(campaign.image_url ?? campaignArtUrl(campaign), BoxArtSize.ROW)}
              kind={PictureKind.GAME}
              size={ThumbSize.MD}
              fallback={{ name: campaign.name }}
            />
          {/snippet}
          {#snippet badges()}
            <Badge
              text={t.catalogue_rewards({
                rewardCount: campaign.drops.length,
                formattedRewardCount: strong(number(campaign.drops.length)),
              })}
              meaning={BadgeMeaning.COUNT}
            />
            {#if campaign.in_inventory}
              <Badge text={t.campaigns_filter_in_progress()} meaning={BadgeMeaning.PENDING} />
            {/if}
          {/snippet}
        </ListRow>
      {/each}
    </List>
  {/if}
</Dialog>
