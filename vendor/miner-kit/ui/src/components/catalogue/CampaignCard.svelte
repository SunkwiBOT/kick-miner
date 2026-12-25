<script lang="ts">
  import type { Snippet } from "svelte";

  import { queueReasonView } from "../../lib/accounts/campaign-states.utils";
  import type { CampaignType } from "../../lib/bindings/CampaignType";
  import { QueueReason } from "../../lib/bindings/QueueReason";
  import { BoxArtSize } from "../../lib/format.constants";
  import { boxArt, number, shortDuration } from "../../lib/format.utils";
  import { nameText, strong } from "../../lib/text.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { ticker } from "../../lib/state/ticker.svelte";
  import { NEW_MS, URGENT_MS } from "./catalogue.constants";
  import { NEW_VIEW } from "../../lib/badge-views.constants";
  import { badgeProps } from "../../lib/badge-views.utils";
  import { campaignDates } from "../../lib/accounts/why.utils";
  import Badge from "../ui/Badge.svelte";
  import RichText from "../ui/RichText.svelte";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import { CARD_LIFT_CLASSES } from "../ui/ui.constants";
  import { PictureKind, ThumbSize } from "../ui/picture.constants";
  import Thumb from "../ui/Thumb.svelte";
  import Tip from "../ui/Tip.svelte";
  import LinkBadge from "./LinkBadge.svelte";
  import { linkFacet } from "../../lib/accounts/campaign-groups.utils";
  import TimeLeftBadge from "./TimeLeftBadge.svelte";
  import CategoryName from "../ui/CategoryName.svelte";
  import LinkText from "../ui/LinkText.svelte";
  import { LinkMark, LinkSize } from "../ui/link.constants";
  import { categoryArt } from "../../lib/catalogue/categories.utils";

  type CampaignCardPropsType = {
    campaign: CampaignType;
    ordered: boolean;
    cover?: Snippet;
    tags?: Snippet;
    onopen: (campaign: CampaignType) => void;
  };

  let { campaign, ordered, cover, tags, onopen }: CampaignCardPropsType = $props();

  const left = $derived(new Date(campaign.ends_at).getTime() - ticker.now);
  const isNew = $derived(ticker.now - new Date(campaign.starts_at).getTime() < NEW_MS);
  const art = $derived(boxArt(campaign.category.box_art_url, BoxArtSize.CARD));
</script>

<button
  class="group/link group flex min-w-0 flex-col gap-1.5 rounded-lg text-left outline-none"
  type="button"
  onclick={() => onopen(campaign)}
>
  <span
    class="relative block aspect-[3/4] overflow-hidden rounded-lg bg-muted {CARD_LIFT_CLASSES}"
    data-over-picture
  >
    <Thumb
      src={art}
      kind={PictureKind.BOX_ART}
      size={ThumbSize.COVER}
      fallback={{ name: campaign.category.name }}
    />
    {@render cover?.()}
    {#if left > 0}
      <span class="absolute bottom-1.5 left-1.5 flex max-w-full">
        <TimeLeftBadge text={strong(shortDuration(left))} urgent={left < URGENT_MS} />
      </span>
    {:else}
      <span class="absolute bottom-1.5 left-1.5 flex max-w-full">
        <Badge text={t.campaign_ended()} meaning={BadgeMeaning.ENDED} />
      </span>
    {/if}
    {#if ordered || isNew}
      <span class="absolute top-1.5 right-1.5 flex max-w-full">
        {#if ordered}
          <Badge {...queueReasonView(QueueReason.ORDERED)} />
        {:else}
          <Badge {...badgeProps(NEW_VIEW)} />
        {/if}
      </span>
    {/if}
  </span>
  <Tip text={nameText(campaign.name)} whenCut={true}>
    {#snippet children(props)}
      <span
        {...props}
        tabindex="-1"
        class="line-clamp-2 min-h-[2lh] text-hint leading-tight font-semibold"
      >
        <LinkText text={campaign.name} mark={LinkMark.NONE} size={LinkSize.MD} fit={false} />
      </span>
    {/snippet}
  </Tip>
  <span class="-mt-1 flex min-w-0 text-xs text-muted-foreground">
    <CategoryName
      name={campaign.category.name}
      url={null}
      art={categoryArt(campaign.category.name, campaign.category.box_art_url)}
      size={ThumbSize.XS}
    />
  </span>
  <span class="text-xs text-muted-foreground" data-campaign-dates>
    <RichText text={campaignDates(campaign.starts_at, campaign.ends_at)} />
  </span>
  <span class="flex flex-wrap gap-1">
    <Badge
      text={t.catalogue_rewards({
        rewardCount: campaign.drops.length,
        formattedRewardCount: strong(number(campaign.drops.length)),
      })}
      meaning={BadgeMeaning.COUNT}
    />
    <LinkBadge link={linkFacet(campaign)} />
    {@render tags?.()}
  </span>
</button>
