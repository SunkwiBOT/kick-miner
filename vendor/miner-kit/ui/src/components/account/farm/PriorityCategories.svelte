<script lang="ts">
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import type { CampaignType } from "../../../lib/bindings/CampaignType";
  import type { CategoryEntryType } from "../../../lib/bindings/CategoryEntryType";
  import { LinkFacet } from "../../../lib/accounts/campaign-groups.constants";
  import { linkFacet } from "../../../lib/accounts/campaign-groups.utils";
  import { BadgeMeaning } from "../../../lib/badge-meanings.constants";
  import { campaignsOf } from "../../../lib/catalogue/catalogue.svelte";
  import {
    catalogueCategory,
    categoryEntryKey,
    CategorySet,
    sameCategory,
    textCategory,
  } from "../../../lib/catalogue/categories.utils";
  import { runningCampaigns } from "../../../lib/catalogue/timeline.utils";
  import { number } from "../../../lib/format.utils";
  import { openCampaignSheet } from "../../../lib/state/sheets";
  import { strong } from "../../../lib/text.utils";
  import { subsRequiredOf } from "../../../lib/accounts/drops.utils";
  import { dropDone, dropOwned } from "../../../platform/drops";
  import Badge from "../../ui/Badge.svelte";
  import LinkText from "../../ui/LinkText.svelte";
  import Thumb from "../../ui/Thumb.svelte";
  import { LinkMark, LinkSize } from "../../ui/link.constants";
  import CampaignChooserDialog from "../../catalogue/CampaignChooserDialog.svelte";
  import LinkBadge from "../../catalogue/LinkBadge.svelte";
  import SubRequiredBadge from "../../catalogue/SubRequiredBadge.svelte";
  import {
    editPriorityCategories,
    movePriorityCategory,
  } from "../../../lib/accounts/drops-edits.utils";
  import { PLATFORM_STEAM_OWNED } from "../../../platform/farm";
  import { BoxArtSize } from "../../../lib/format.constants";
  import { boxArt } from "../../../lib/format.utils";
  import { shownName, t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { ticker } from "../../../lib/state/ticker.svelte";
  import { categoryMarker } from "../../../lib/text.utils";
  import ConfirmDialog from "../../ui/ConfirmDialog.svelte";
  import Icon from "../../ui/Icon.svelte";
  import IconButton from "../../ui/IconButton.svelte";
  import SortableList from "../../ui/SortableList.svelte";
  import TiledArt from "../../ui/TiledArt.svelte";
  import Tip from "../../ui/Tip.svelte";
  import { ButtonSize, ButtonVariant } from "../../ui/button.constants";
  import { PictureKind, ThumbSize } from "../../ui/picture.constants";

  type PriorityCategoriesPropsType = { account: AccountSnapshotType };

  let { account }: PriorityCategoriesPropsType = $props();

  // ! Under the farm list's « Priority categories » row: its categories, in their order.
  const farm = $derived(account.settings.farm);
  const steamOwned = $derived(new CategorySet(PLATFORM_STEAM_OWNED(account)));

  let removing = $state<CategoryEntryType | null>(null);
  let chooser = $state<CampaignType[] | null>(null);

  const live = $derived(runningCampaigns(campaignsOf(account), ticker.now));

  // ! What a category offers this account now: its running campaigns, their rewards still to get,
  // and what the account must do first (link, subscribe).
  const offerOf = (entry: CategoryEntryType) => {
    const campaigns = live.filter((c) =>
      sameCategory({ id: c.category.id, name: c.category.name }, entry),
    );
    const open = campaigns.flatMap((c) => c.drops.filter((d) => !dropDone(d) && !dropOwned(d)));

    return {
      campaigns,
      open,
      unlinked: campaigns.find((c) => linkFacet(c) === LinkFacet.NOT_LINKED),
      subs: subsRequiredOf(open),
    };
  };

  // ! Its name opens its campaign, or the chooser when it has several; with none, it is no link.
  const openOffer = (campaigns: CampaignType[]): void => {
    if (campaigns.length === 1) {
      openCampaignSheet(campaigns[0], account.id);
    } else {
      chooser = campaigns;
    }
  };
</script>

<div class="flex flex-col gap-2" data-priority-categories>
  <SortableList
    items={farm.priority_categories}
    key={categoryEntryKey}
    name={(entry) => entry.name}
    empty={t.drops_priority_empty()}
    upLabel={t.common_up()}
    downLabel={t.common_down()}
    onreorder={(rows, moved) => movePriorityCategory(account, rows, moved)}
  >
    {#snippet background(entry)}
      {@const art = boxArt(
        catalogueCategory(entry.name)?.box_art_url ?? entry.box_art_url,
        BoxArtSize.ROW,
      )}
      {#if art}<TiledArt url={art} kind={PictureKind.GAME} grey={false} />{/if}
    {/snippet}
    {#snippet row(entry)}
      {@const known = catalogueCategory(entry.name)}
      {@const offer = offerOf(entry)}
      <!-- ! The game's box art as tall as the row; what it offers on the row's right, or under
      the name when both do not fit, so the name never shrinks away. -->
      <span class="flex min-w-0 flex-1 items-center gap-3" data-priority-category={entry.name}>
        <Thumb
          src={boxArt(known?.box_art_url ?? entry.box_art_url, BoxArtSize.ROW)}
          kind={PictureKind.BOX_ART}
          size={ThumbSize.XL}
          fallback={{ name: entry.name }}
        />
        <span class="flex min-w-0 flex-1 flex-wrap items-center gap-x-3 gap-y-1.5">
          <span class="flex min-w-0 flex-1 basis-40 items-center gap-2">
            {#if offer.campaigns.length > 0}
              <button
                type="button"
                class="group/link flex min-w-0 items-center text-left"
                onclick={() => openOffer(offer.campaigns)}
              >
                <LinkText text={entry.name} mark={LinkMark.NONE} size={LinkSize.MD} fit={true} />
              </button>
            {:else}
              <span class="min-w-0 truncate font-semibold" translate="no">
                {shownName(entry.name)}
              </span>
            {/if}
            {#if steamOwned.has(entry)}
              <!-- ! Owned on one of the account's linked Steam accounts: recognised at a glance. -->
              <Tip text={t.farm_priority_steam_owned()}>
                {#snippet children(props)}
                  <span
                    {...props}
                    class="inline-flex shrink-0 text-muted-foreground"
                    role="img"
                    aria-label={t.farm_priority_steam_owned()}
                  >
                    <Icon name={IconName.STEAM} size={14} />
                  </span>
                {/snippet}
              </Tip>
            {/if}
          </span>
          <span class="ml-auto flex flex-wrap items-center justify-end gap-1.5" data-priority-offer>
            {#if offer.open.length > 0}
              <Badge
                text={t.category_drops_available({
                  count: offer.open.length,
                  formattedCount: strong(number(offer.open.length)),
                })}
                meaning={BadgeMeaning.DROPS}
                icon={IconName.GIFT}
              />
            {:else}
              <Badge
                text={t.priority_category_no_drops()}
                meaning={BadgeMeaning.LABEL}
                icon={IconName.GIFT}
              />
            {/if}
            {#if offer.unlinked}<LinkBadge
                link={LinkFacet.NOT_LINKED}
                problem={{ account, campaign: offer.unlinked, inSheet: false }}
              />{/if}
            {#if offer.subs > 0}<SubRequiredBadge count={offer.subs} />{/if}
          </span>
        </span>
      </span>
    {/snippet}
    {#snippet actions(entry)}
      <IconButton
        icon={IconName.TRASH}
        label={t.confirm_remove()}
        busy={false}
        disabled={false}
        variant={ButtonVariant.DANGER_GHOST}
        size={ButtonSize.SM}
        onclick={() => (removing = entry)}
      />
    {/snippet}
  </SortableList>
</div>

<ConfirmDialog
  open={removing !== null}
  title={t.confirm_remove_category_title()}
  text={t.confirm_remove_category_text({ category: categoryMarker(0) })}
  categories={removing ? [textCategory(removing)] : []}
  confirmLabel={t.confirm_remove()}
  busyLabel={t.confirm_removing()}
  confirmIcon={IconName.TRASH}
  confirmVariant={ButtonVariant.DANGER}
  busy={false}
  onconfirm={() => {
    const category = removing;
    removing = null;

    if (category) {
      editPriorityCategories(
        account,
        farm.priority_categories.filter((g) => categoryEntryKey(g) !== categoryEntryKey(category)),
      );
    }
  }}
  oncancel={() => (removing = null)}
/>

<CampaignChooserDialog
  campaigns={chooser}
  onopen={(campaign) => {
    chooser = null;
    openCampaignSheet(campaign, account.id);
  }}
  onclose={() => (chooser = null)}
/>
