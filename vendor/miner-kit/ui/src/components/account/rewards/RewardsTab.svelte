<script lang="ts">
  import { CampaignGroup } from "../../../lib/accounts/campaign-groups.constants";
  import {
    expectedStartIn,
    facetOptions,
    visibleCampaigns,
    type AccountCampaignType,
  } from "../../../lib/accounts/campaign-groups.utils";
  import {
    campaignStateView,
    etaView,
    filterOptions,
    groupEmpty,
    overlaid,
    timelineTag,
  } from "../../../lib/accounts/campaign-states.utils";
  import { accountUnread } from "../../../lib/accounts/places.utils";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import { PLATFORM_PLACES } from "../../../platform/page-views";
  import type { CampaignType } from "../../../lib/bindings/CampaignType";
  import { campaignsOf } from "../../../lib/catalogue/catalogue.svelte";
  import { TIMELINE_VIEW_PARAM, TimelineView } from "../../../lib/catalogue/timeline.constants";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import type { IconName } from "../../../lib/icons.constants";
  import { normalizeSearch } from "../../../lib/search/search.utils";
  import { CAMPAIGN_FACET_FILTER } from "../../../lib/accounts/campaign-groups.constants";
  import { FACET_KEYS } from "../../../lib/accounts/campaign-groups.utils";
  import { openSearch, openTab, showFilter, showSearch } from "../../../lib/state/router";
  import { ticker } from "../../../lib/state/ticker.svelte";
  import { strong } from "../../../lib/text.utils";
  import CampaignBrowser from "../../catalogue/CampaignBrowser.svelte";
  import { ListSize } from "../../ui/virtual-list.constants";
  import CampaignChooserDialog from "../../catalogue/CampaignChooserDialog.svelte";
  import CampaignOverlay from "../../catalogue/CampaignOverlay.svelte";
  import { CATALOGUE_SORTS, QUEUE_SORTS } from "../../catalogue/catalogue.constants";
  import ViewToggle from "../../catalogue/ViewToggle.svelte";
  import Badge from "../../ui/Badge.svelte";
  import EmptyState from "../../ui/EmptyState.svelte";
  import MultiSelect from "../../ui/MultiSelect.svelte";
  import SearchField from "../../ui/SearchField.svelte";
  import Filter from "../../ui/Filter.svelte";
  import FilterBar from "../../ui/FilterBar.svelte";
  import { MenuAlign } from "../../ui/menu.constants";

  type RewardsTabPropsType = {
    account: AccountSnapshotType;
    group: CampaignGroup;
    entries: AccountCampaignType[];
    icon: IconName;
    query: string;
    hidden: string[];
    onopen: (campaign: CampaignType) => void;
  };

  let { account, group, entries, icon, query, hidden, onopen }: RewardsTabPropsType = $props();

  let chooser = $state<CampaignType[] | null>(null);

  const view = $derived(
    openTab(TIMELINE_VIEW_PARAM, Object.values(TimelineView), TimelineView.TIMELINE),
  );
  const options = $derived(filterOptions(facetOptions(entries)));
  const offered = $derived(options.map((option) => option.value));
  const ticked = $derived(offered.filter((key) => !hidden.includes(key)));

  const shown = $derived(visibleCampaigns(entries, normalizeSearch(query), new Set(hidden)));

  // ! With any campaign at all, the list was read: an empty group is then a true one.
  const unread = $derived(
    campaignsOf(account).length === 0 ? accountUnread(account, PLATFORM_PLACES) : null,
  );

  const byId = $derived(new Map(entries.map((entry) => [entry.campaign.id, entry])));

  const startsIn = (entry: AccountCampaignType): number | null =>
    entry.queued ? expectedStartIn(account, entry.queued, ticker.now) : null;

  const showFacets = (next: string[]): void =>
    showFilter(
      CAMPAIGN_FACET_FILTER,
      FACET_KEYS,
      FACET_KEYS.filter((key) =>
        offered.includes(key) ? next.includes(key) : !hidden.includes(key),
      ),
    );
</script>

<FilterBar>
  {#snippet filters()}
    <Filter search={true}>
      <SearchField
        placeholder={t.campaigns_search_placeholder()}
        aria-label={t.campaigns_search_placeholder()}
        bind:value={openSearch, showSearch}
        busy={false}
      />
    </Filter>
    {#if options.length > 0}
      <Filter>
        <MultiSelect
          values={ticked}
          {options}
          label={t.rewards_filter()}
          allLabel={t.rewards_filter_all()}
          noneLabel={t.rewards_filter_none()}
          countLabel={(count) => t.rewards_filter_count({ choiceCount: strong(count) })}
          align={MenuAlign.LEFT}
          searchable={true}
          onchange={showFacets}
        />
      </Filter>
    {/if}
  {/snippet}
  {#snippet actions()}<ViewToggle {view} />{/snippet}
</FilterBar>

<CampaignBrowser
  campaigns={shown.map((entry) => entry.campaign)}
  {view}
  sorts={group === CampaignGroup.TO_MINE ? QUEUE_SORTS : CATALOGUE_SORTS}
  ordered={(campaign) => account.settings.farm.campaign_order.includes(campaign.id)}
  tagOf={(campaign) => {
    const entry = byId.get(campaign.id);

    return entry && timelineTag(entry, startsIn(entry), ticker.now);
  }}
  size={ListSize.BOX}
  {onopen}
  onopengroup={(campaigns) => (chooser = campaigns)}
>
  {#snippet cover(campaign)}
    {@const entry = byId.get(campaign.id)}
    {#if entry && overlaid(entry.state)}
      <CampaignOverlay {...campaignStateView(entry, ticker.now)} />
    {/if}
  {/snippet}
  {#snippet tags(campaign)}
    {@const entry = byId.get(campaign.id)}
    {#if entry && !overlaid(entry.state)}
      {@const next = startsIn(entry)}
      {@const pill = next === null ? campaignStateView(entry, ticker.now) : etaView(next)}
      <Badge
        text={pill.text}
        meaning={pill.meaning}
        icon={pill.icon}
        hint={pill.hint}
        categories={pill.categories}
      />
    {/if}
  {/snippet}
  {#snippet empty()}
    <EmptyState
      text={entries.length ? t.campaigns_empty() : (unread ?? groupEmpty(group))}
      {icon}
    />
  {/snippet}
</CampaignBrowser>
<CampaignChooserDialog
  campaigns={chooser}
  onopen={(campaign) => {
    chooser = null;
    onopen(campaign);
  }}
  onclose={() => (chooser = null)}
/>
