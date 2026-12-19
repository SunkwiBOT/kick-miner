<script lang="ts">
  import type { Snippet } from "svelte";

  import type { CampaignType } from "../../lib/bindings/CampaignType";
  import {
    TIMELINE_ZOOM_PARAM,
    TIMELINE_ZOOMS,
    TimelineView,
    TimelineZoom,
  } from "../../lib/catalogue/timeline.constants";
  import { campaignTimelineRows, type TimelineTagType } from "../../lib/catalogue/timeline.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { openTab, showTab } from "../../lib/state/router";
  import { ticker } from "../../lib/state/ticker.svelte";
  import Segmented from "../ui/Segmented.svelte";
  import VirtualList from "../ui/VirtualList.svelte";
  import type { ListSize } from "../ui/virtual-list.constants";
  import CampaignCard from "./CampaignCard.svelte";
  import Timeline from "./Timeline.svelte";
  import ViewToggle from "./ViewToggle.svelte";
  import {
    CAMPAIGN_CARD_ESTIMATE_PX,
    CAMPAIGN_CARD_GRID,
    CAMPAIGN_SORT_PARAM,
    type CampaignSort,
  } from "./catalogue.constants";
  import { sortCampaigns, sortOptions, zoomOptions } from "./catalogue.utils";

  type CampaignBrowserPropsType = {
    campaigns: CampaignType[];
    view: TimelineView;
    sorts: readonly [CampaignSort, ...CampaignSort[]];
    ordered: (campaign: CampaignType) => boolean;
    tagOf: (campaign: CampaignType) => TimelineTagType | undefined;
    cover?: Snippet<[CampaignType]>;
    tags?: Snippet<[CampaignType]>;
    empty: Snippet;
    // ! The page's own filters, on the line of the zoom or the sort.
    filters?: Snippet;
    // ! The Calendar / Cards switch, in that same line's empty space.
    viewToggle?: boolean;
    // ! `ListSize.WHOLE` where the campaigns are their page's only module.
    size: ListSize;
    onopen: (campaign: CampaignType) => void;
    onopengroup: (campaigns: CampaignType[]) => void;
  };

  let {
    campaigns,
    view,
    sorts,
    ordered,
    tagOf,
    cover,
    tags,
    empty,
    filters,
    viewToggle = false,
    size,
    onopen,
    onopengroup,
  }: CampaignBrowserPropsType = $props();

  const sort = $derived(openTab(CAMPAIGN_SORT_PARAM, sorts, sorts[0]));
  const zoom = $derived(openTab(TIMELINE_ZOOM_PARAM, TIMELINE_ZOOMS, TimelineZoom.TWO_WEEKS));
  const sorted = $derived(sortCampaigns(campaigns, sort));
  const rows = $derived(campaignTimelineRows(campaigns, tagOf));
</script>

<div class="flex flex-wrap items-center gap-3">
  {@render filters?.()}
  {#if view === TimelineView.CARDS}
    <Segmented
      value={sort}
      options={sortOptions(sorts)}
      label={t.catalogue_sort()}
      onchange={(next) => showTab(CAMPAIGN_SORT_PARAM, next)}
    />
  {:else}
    <Segmented
      value={zoom}
      options={zoomOptions()}
      label={t.timeline_zoom()}
      onchange={(next) => showTab(TIMELINE_ZOOM_PARAM, next)}
    />
  {/if}
  {#if viewToggle}<ViewToggle {view} />{/if}
</div>

{#if campaigns.length === 0}
  {@render empty()}
{:else if view === TimelineView.TIMELINE}
  <Timeline {rows} now={ticker.now} {zoom} {size} {onopen} {onopengroup} />
{:else}
  <VirtualList
    items={sorted}
    key={(campaign) => campaign.id}
    grid={CAMPAIGN_CARD_GRID}
    estimate={CAMPAIGN_CARD_ESTIMATE_PX}
    {size}
  >
    {#snippet item(campaign)}
      {#snippet ownCover()}{@render cover?.(campaign)}{/snippet}
      {#snippet ownTags()}{@render tags?.(campaign)}{/snippet}
      <CampaignCard
        {campaign}
        ordered={ordered(campaign)}
        cover={ownCover}
        tags={ownTags}
        {onopen}
      />
    {/snippet}
  </VirtualList>
{/if}
