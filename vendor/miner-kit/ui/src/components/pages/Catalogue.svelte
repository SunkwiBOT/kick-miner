<script lang="ts">
  import type { SnapshotType } from "../../lib/bindings/SnapshotType";
  import { describeCode } from "../../lib/errors/errors.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { SITE } from "../../lib/partners.constants";
  import { openSearch, openTab, showSearch, showTab } from "../../lib/state/router";
  import { RouteParam } from "../../lib/state/routes.constants";
  import type { TabGroupType } from "../../lib/state/tabs.utils";
  import { openCampaignSheet } from "../../lib/state/sheets";
  import { ticker } from "../../lib/state/ticker.svelte";
  import { campaignMatches } from "../../lib/catalogue/campaign.utils";
  import { filteredCampaigns } from "../../lib/catalogue/campaign-filters.utils";
  import { runningCampaigns } from "../../lib/catalogue/timeline.utils";
  import { normalizeSearch } from "../../lib/search/search.utils";
  import { strong } from "../../lib/text.utils";
  import { liveAgo } from "../../lib/time/time.utils";
  import CampaignBrowser from "../catalogue/CampaignBrowser.svelte";
  import CampaignChooserDialog from "../catalogue/CampaignChooserDialog.svelte";
  import {
    CAMPAIGN_FILTER_PARAM,
    CampaignFilter,
    TIMELINE_VIEW_PARAM,
    TimelineView,
  } from "../../lib/catalogue/timeline.constants";
  import EmptyState from "../ui/EmptyState.svelte";
  import ErrorLogsLink from "../ui/ErrorLogsLink.svelte";
  import PageBody from "../ui/PageBody.svelte";
  import PageHeader from "../ui/PageHeader.svelte";
  import LiveText from "../ui/LiveText.svelte";
  import SearchField from "../ui/SearchField.svelte";
  import Filter from "../ui/Filter.svelte";
  import Segmented from "../ui/Segmented.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { CATALOGUE_SORTS } from "../catalogue/catalogue.constants";
  import { ListSize } from "../ui/virtual-list.constants";
  import { catalogue } from "../../lib/catalogue/catalogue.svelte";
  import type { CampaignType } from "../../lib/bindings/CampaignType";
  import { shownApart } from "../../lib/state/page-views";
  import { PLATFORM_CAMPAIGN_KINDS } from "../../platform/drops-tabs";
  import { PLATFORM_CATALOGUE_KINDS } from "../../platform/page-views";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";

  type CataloguePropsType = { snapshot: SnapshotType };

  let { snapshot }: CataloguePropsType = $props();

  // ! The Drops campaigns' own kind; the platform's kinds follow it. Each item is one or the
  // other: no kind shows them all.
  const DROPS_KIND = "drops";

  const kinds = [
    {
      value: DROPS_KIND,
      label: () => t.nav_kind_drops(),
      icon: IconName.GIFT,
      meaning: BadgeMeaning.DROPS,
      count: () => runningCampaigns(catalogue.campaigns, ticker.now).length,
    },
    ...PLATFORM_CATALOGUE_KINDS,
  ];
  const values = kinds.map((item) => item.value);
  const KIND_PARAM: TabGroupType<string> = {
    param: RouteParam.KIND,
    slugs: Object.fromEntries(values.map((value) => [value, value])),
  };

  let chooser = $state<CampaignType[] | null>(null);

  const query = $derived(openSearch());
  const kind = $derived(openTab(KIND_PARAM, values, DROPS_KIND));
  const platformKind = $derived(PLATFORM_CATALOGUE_KINDS.find((item) => item.value === kind));
  const view = $derived(
    openTab(TIMELINE_VIEW_PARAM, Object.values(TimelineView), TimelineView.TIMELINE),
  );

  const filter = $derived(
    openTab(CAMPAIGN_FILTER_PARAM, Object.values(CampaignFilter), CampaignFilter.RUNNING),
  );

  const lists = $derived.by(() => {
    const filtered = filteredCampaigns(catalogue.campaigns, snapshot.accounts, ticker.now);

    return {
      ...filtered,
      [CampaignFilter.CLAIMED]: filtered[CampaignFilter.CLAIMED].filter(
        (campaign) => !shownApart(campaign, PLATFORM_CAMPAIGN_KINDS),
      ),
    };
  });
  const needle = $derived(normalizeSearch(query));
  const matching = (campaigns: CampaignType[]): CampaignType[] =>
    campaigns.filter((c) => campaignMatches(c, needle));
  const active = $derived(matching(lists[filter]));

  const filterLabels: Record<CampaignFilter, () => string> = {
    [CampaignFilter.ALL]: () => t.catalogue_filter_all(),
    [CampaignFilter.RUNNING]: () => t.catalogue_filter_running(),
    [CampaignFilter.UPCOMING]: () => t.catalogue_filter_upcoming(),
    [CampaignFilter.CLAIMED]: () => t.catalogue_filter_claimed(),
  };

  const filterOptions = $derived(
    Object.values(CampaignFilter).map((value) => ({
      value,
      label: filterLabels[value](),
      count: matching(lists[value]).length,
      total: lists[value].length,
    })),
  );
</script>

{#snippet logs()}<ErrorLogsLink accountId={null} />{/snippet}

<PageBody>
  {#if PLATFORM_CATALOGUE_KINDS.length > 0}
    <div class="flex flex-wrap items-center gap-3" data-catalogue-views>
      <Segmented
        value={kind}
        options={kinds.map((item) => ({
          value: item.value,
          label: item.label(),
          icon: item.icon,
          meaning: item.meaning,
          count: item.count(),
        }))}
        label={t.nav_kind_label()}
        onchange={(next) => showTab(KIND_PARAM, next)}
      />
    </div>
  {/if}

  {#if platformKind}
    {@const KindView = platformKind.component}
    <KindView {snapshot} {view} />
  {:else}
    <PageHeader
      intro={t.catalogue_intro({
        site: SITE.product,
        minutes: strong(Math.round(snapshot.catalog.interval_seconds / 60)),
      })}
    >
      {#snippet meta()}
        {#if snapshot.catalog.updated_at}
          <span class="flex flex-wrap gap-x-4">
            <LiveText
              live={liveAgo(snapshot.catalog.updated_at, ticker.now, (updatedTime) =>
                t.catalogue_last_update({ updatedTime }),
              )}
            />
            {#if snapshot.catalog.fetched_at}
              <LiveText
                live={liveAgo(snapshot.catalog.fetched_at, ticker.now, (fetchedTime) =>
                  t.catalogue_fetched({
                    fetchedTime,
                    minutes: strong(Math.round(snapshot.catalog.interval_seconds / 60)),
                  }),
                )}
              />
            {/if}
          </span>
        {/if}
      {/snippet}
      <Filter search={true}>
        <SearchField
          placeholder={t.campaigns_search_placeholder()}
          aria-label={t.campaigns_search_placeholder()}
          bind:value={openSearch, showSearch}
          busy={false}
        />
      </Filter>
    </PageHeader>

    <CampaignBrowser
      campaigns={active}
      {view}
      sorts={CATALOGUE_SORTS}
      ordered={() => false}
      tagOf={() => undefined}
      viewToggle={true}
      size={ListSize.WHOLE}
      onopen={(campaign) => openCampaignSheet(campaign, null)}
      onopengroup={(campaigns) => (chooser = campaigns)}
    >
      {#snippet filters()}<Segmented
          value={filter}
          options={filterOptions}
          label={t.catalogue_filter()}
          onchange={(next) => showTab(CAMPAIGN_FILTER_PARAM, next)}
        />{/snippet}
      {#snippet empty()}
        <EmptyState
          text={snapshot.catalog.problem
            ? t.dashboard_catalog_error({ error: describeCode(snapshot.catalog.problem) })
            : filter === CampaignFilter.RUNNING && lists[filter].length === 0
              ? t.catalogue_none()
              : t.catalogue_empty()}
          icon={IconName.GIFT}
          action={snapshot.catalog.problem ? logs : undefined}
        />
      {/snippet}
    </CampaignBrowser>
    <CampaignChooserDialog
      campaigns={chooser}
      onopen={(campaign) => {
        chooser = null;
        openCampaignSheet(campaign, null);
      }}
      onclose={() => (chooser = null)}
    />
  {/if}
</PageBody>
