<script lang="ts">
  import { accountUnread } from "../../../lib/accounts/places.utils";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import { PLATFORM_PLACES } from "../../../platform/page-views";
  import type { CampaignType } from "../../../lib/bindings/CampaignType";
  import {
    campaignEnd,
    campaignOwnArt,
    rewardMatches,
    type RewardType,
  } from "../../../lib/catalogue/campaign.utils";
  import { BoxArtSize } from "../../../lib/format.constants";
  import { boxArt } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { normalizeSearch } from "../../../lib/search/search.utils";
  import { openSearch, openTab, showSearch, showTab } from "../../../lib/state/router";
  import { ticker } from "../../../lib/state/ticker.svelte";
  import { nameText, strong } from "../../../lib/text.utils";
  import { formatDate } from "../../../lib/time/time.utils";
  import { campaignDates } from "../../../lib/accounts/why.utils";
  import { dropClaimedAt } from "../../../platform/drops";
  import BadgeTile from "../../ui/BadgeTile.svelte";
  import EmptyState from "../../ui/EmptyState.svelte";
  import ListRow from "../../ui/ListRow.svelte";
  import Panel from "../../ui/Panel.svelte";
  import PanelColumns from "../../ui/PanelColumns.svelte";
  import SearchField from "../../ui/SearchField.svelte";
  import Select from "../../ui/Select.svelte";
  import Filter from "../../ui/Filter.svelte";
  import Thumb from "../../ui/Thumb.svelte";
  import { MenuAlign } from "../../ui/menu.constants";
  import { PictureKind, ThumbSize } from "../../ui/picture.constants";
  import { PanelWidth } from "../../ui/ui.constants";
  import { CLAIMED_SORT_PARAM, InventorySort } from "./inventory.constants";
  import { sortRewards } from "./inventory.utils";

  type InventoryClaimedTabPropsType = {
    account: AccountSnapshotType;
    claimed: RewardType[];
    onopen: (campaign: CampaignType) => void;
  };

  let { account, claimed, onopen }: InventoryClaimedTabPropsType = $props();

  const query = $derived(openSearch());
  const sort = $derived(
    openTab(CLAIMED_SORT_PARAM, Object.values(InventorySort), InventorySort.NEWEST),
  );

  const sortOptions = $derived([
    { value: InventorySort.NEWEST, label: t.inventory_sort_newest() },
    { value: InventorySort.OLDEST, label: t.inventory_sort_oldest() },
    { value: InventorySort.GAME, label: t.inventory_sort_game() },
    { value: InventorySort.NAME, label: t.inventory_sort_name() },
  ]);

  const claimedAt = (item: RewardType): number | null => {
    const at = dropClaimedAt(account, item.drop.id);

    return at ? Date.parse(at) : null;
  };

  const needle = $derived(normalizeSearch(query));
  const matching = $derived(claimed.filter((item) => rewardMatches(item, needle)));
  const sorted = $derived(sortRewards(matching, sort, claimedAt));

  type ClaimedGroupType = { campaign: CampaignType; items: RewardType[] };

  // ! One header per campaign (its own picture and name, its game under it), its items below:
  // each campaign's items keep the sorted order, a group landing where its first item did.
  const groups = $derived.by((): ClaimedGroupType[] => {
    const byId = new Map<string, ClaimedGroupType>();

    for (const item of sorted) {
      const found = byId.get(item.campaign.id);

      if (found) {
        found.items.push(item);
      } else {
        byId.set(item.campaign.id, { campaign: item.campaign, items: [item] });
      }
    }

    return [...byId.values()];
  });

  // ! The campaign's own name and game already sit in its group header: a tile only names its
  // own reward and when it was claimed.
  const details = (item: RewardType): string[] => {
    const at = dropClaimedAt(account, item.drop.id);

    return at ? [t.inventory_claimed_on({ date: strong(formatDate(at, false)) })] : [];
  };
</script>

<Panel title={t.inventory_claimed()} count={claimed.length}>
  {#snippet actions()}
    {#if claimed.length > 1}
      <!-- ! The panel's actions size to their content: a definite search width that may shrink
           keeps the sort beside it, where a percentage width would take the whole row. -->
      <div class="flex items-center gap-2.5">
        <div class="w-80 min-w-0">
          <SearchField
            placeholder={t.inventory_search_placeholder()}
            aria-label={t.inventory_search_placeholder()}
            bind:value={openSearch, showSearch}
            busy={false}
          />
        </div>
        <Filter>
          <Select
            value={sort}
            options={sortOptions}
            label={t.inventory_sort_label()}
            align={MenuAlign.RIGHT}
            onchange={(next) => showTab(CLAIMED_SORT_PARAM, next)}
          />
        </Filter>
      </div>
    {/if}
  {/snippet}
  {#if claimed.length === 0}
    <EmptyState text={accountUnread(account, PLATFORM_PLACES) ?? t.inventory_empty_claimed()} />
  {:else if groups.length === 0}
    <EmptyState text={t.inventory_search_empty()} />
  {:else}
    <div data-claimed-groups>
      <PanelColumns width={PanelWidth.XL} list={true}>
        {#each groups as group (group.campaign.id)}
          <ListRow
            title={group.campaign.name}
            details={[
              nameText(group.campaign.category.name),
              campaignDates(group.campaign.starts_at, group.campaign.ends_at),
              campaignEnd(group.campaign.ends_at, ticker.now),
            ]}
            onopen={() => onopen(group.campaign)}
            muted={false}
          >
            {#snippet lead()}
              <Thumb
                src={boxArt(campaignOwnArt(group.campaign), BoxArtSize.ROW)}
                kind={PictureKind.BOX_ART}
                size={ThumbSize.LG}
                fallback={{ name: group.campaign.name }}
              />
            {/snippet}
            {#snippet below()}
              <ul
                class="grid grid-cols-[repeat(auto-fill,minmax(min(220px,100%),1fr))] gap-2.5 pt-1"
              >
                {#each group.items as item (item.drop.id)}
                  <li class="grid">
                    <BadgeTile
                      image={item.drop.benefits.at(0)?.image_url}
                      title={item.drop.name}
                      details={details(item)}
                      small={true}
                      tooltip={true}
                      cover={true}
                      onclick={() => onopen(group.campaign)}
                    />
                  </li>
                {/each}
              </ul>
            {/snippet}
          </ListRow>
        {/each}
      </PanelColumns>
    </div>
  {/if}
</Panel>
