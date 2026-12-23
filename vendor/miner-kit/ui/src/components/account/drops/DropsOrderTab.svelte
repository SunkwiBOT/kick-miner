<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { cn } from "$lib/utils";
  import {
    notPinnedView,
    queueReasonView,
    queueStateView,
  } from "../../../lib/accounts/campaign-states.utils";
  import { farmOrder, type FarmOrderRowType } from "../../../lib/accounts/farm-order.utils";
  import { followFarm } from "../../../lib/accounts/reward-folds.svelte";
  import {
    reorderWithin,
    resetQueue,
    setIgnored,
    setPinned,
  } from "../../../lib/accounts/drops-edits.utils";
  import { ignoredCampaign, queuedView } from "../../../lib/accounts/drops.utils";
  import { UNKNOWN_CAMPAIGN_VIEW } from "../../../lib/badge-views.constants";
  import { badgeProps } from "../../../lib/badge-views.utils";
  import {
    type CampaignGameType,
    campaignGameOf,
    excludeGamesIn,
    gameExcludedIn,
  } from "../../../lib/accounts/game-exclusion.utils";
  import { campaignOf } from "../../../lib/catalogue/catalogue.svelte";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import type { CampaignType } from "../../../lib/bindings/CampaignType";
  import { QueueReason } from "../../../lib/bindings/QueueReason";
  import {
    campaignArtUrl,
    campaignEnd,
    campaignHeading,
    campaignSubtitle,
  } from "../../../lib/catalogue/campaign.utils";
  import { BoxArtSize } from "../../../lib/format.constants";
  import { boxArt, liveCount } from "../../../lib/format.utils";
  import { shownName, t } from "../../../lib/i18n/i18n.svelte";
  import { changeAccounts, gamesChange } from "../../../lib/state/bulk.svelte";
  import { ticker } from "../../../lib/state/ticker.svelte";
  import { linkMarker, nameText, strong } from "../../../lib/text.utils";
  import { campaignDates, queueWhy } from "../../../lib/accounts/why.utils";
  import TextButton from "../../ui/TextButton.svelte";
  import PinnedRulesNotice from "../../PinnedRulesNotice.svelte";
  import WhyBadge from "../WhyBadge.svelte";
  import CampaignRewardProgress from "../CampaignRewardProgress.svelte";
  import { CampaignRewards } from "../campaign-rewards.constants";
  import LinkBadge from "../../catalogue/LinkBadge.svelte";
  import { LinkFacet } from "../../../lib/accounts/campaign-groups.constants";
  import { linkFacet } from "../../../lib/accounts/campaign-groups.utils";
  import Badge from "../../ui/Badge.svelte";
  import DetailLine from "../../ui/DetailLine.svelte";
  import Icon from "../../ui/Icon.svelte";
  import IconButton from "../../ui/IconButton.svelte";
  import LinkText from "../../ui/LinkText.svelte";
  import Panel from "../../ui/Panel.svelte";
  import SortableList from "../../ui/SortableList.svelte";
  import Spinner from "../../ui/Spinner.svelte";
  import Thumb from "../../ui/Thumb.svelte";
  import {
    BUTTON_VARIANT_CLASSES,
    BUTTON_VARIANTS,
    ButtonSize,
    ButtonType,
    ButtonVariant,
    ICON_BUTTON_ICON_SIZES,
    ICON_BUTTON_SIZES,
  } from "../../ui/button.constants";
  import { LinkMark, LinkSize } from "../../ui/link.constants";
  import { IconName } from "../../../lib/icons.constants";
  import { PictureKind, ThumbSize } from "../../ui/picture.constants";
  import { MenuAlign } from "../../ui/menu.constants";
  import { RAISED_CLASSES, STRETCHED_BUTTON_CLASSES } from "../../ui/ui.constants";
  import IgnoreMenu from "../../catalogue/IgnoreMenu.svelte";
  import PinButton from "../farm/PinButton.svelte";
  import { farmedForView } from "../../../platform/campaign-views";

  type DropsOrderTabPropsType = {
    account: AccountSnapshotType;
    onopen: (campaign: CampaignType) => void;
  };

  let { account, onopen }: DropsOrderTabPropsType = $props();

  const REMAINING_DIGITS = 4;

  const farm = $derived(account.settings.farm);

  const order = $derived(farmOrder(account));

  $effect.pre(() => followFarm(account));

  const nameOf = ({ id, queued }: FarmOrderRowType): string =>
    campaignOf(account, id)?.name ?? (queued ? queuedView(queued).heading : "");

  let excluding = $state<string | null>(null);

  const excludeGame = async (found: CampaignGameType): Promise<void> => {
    excluding = found.campaignId;
    await changeAccounts([account.id], gamesChange([found.game]), (settings) =>
      excludeGamesIn(settings, [found]),
    );
    excluding = null;
  };
</script>

<div class="flex flex-col gap-4">
  <PinnedRulesNotice accounts={[account]} />
  <Panel
    title={t.queue_title()}
    description={t.queue_hint({ setting: strong(t.farm_order_title()) })}
  >
    {#snippet actions()}
      <TextButton
        label={t.queue_reset()}
        icon={IconName.REFRESH}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.SM}
        type={ButtonType.BUTTON}
        disabled={false}
        reason={farm.campaign_order.length > 0 ? undefined : t.queue_reset_already()}
        onclick={() => resetQueue(account)}
      />
    {/snippet}
    <SortableList
      items={order}
      key={(entry) => entry.id}
      name={(entry) => nameOf(entry)}
      empty={t.queue_empty()}
      upLabel={t.common_up()}
      downLabel={t.common_down()}
      actionsInLine={true}
      onreorder={(items, moved) =>
        reorderWithin(
          account,
          items.map((entry) => entry.id),
          moved.id,
        )}
    >
      {#snippet row({ id, queued: item })}
        {@const c = campaignOf(account, id)}
        {@const queued = item && queuedView(item)}
        {@const farmed = item && farmedForView(item)}
        {@const state = item ? queueStateView(account, item, ticker.now) : notPinnedView()}
        {@const why = item
          ? queueWhy(item, state)
          : { reasons: [queueReasonView(QueueReason.ORDERED)], delays: [notPinnedView()] }}
        {@const link = c ? linkFacet(c, item?.linked ?? c.linked) : LinkFacet.NO_LINK}
        {@const endsAt = item?.ends_at ?? c?.ends_at}
        {@const subtitle = c ? campaignSubtitle(c) : ""}
        <Thumb
          src={boxArt(c ? campaignArtUrl(c) : queued?.art, BoxArtSize.ROW)}
          kind={PictureKind.BOX_ART}
          size={ThumbSize.XL}
          fallback={{ name: c?.category.name ?? queued?.heading ?? "" }}
        />
        <span class="flex min-w-0 flex-1 flex-col gap-0.5">
          <span class="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1">
            {#if c}
              <button
                class={cn(STRETCHED_BUTTON_CLASSES, "group/link block min-w-0 truncate")}
                type="button"
                onclick={() => onopen(c)}
              >
                <LinkText
                  text={campaignHeading(c)}
                  mark={LinkMark.NONE}
                  size={LinkSize.MD}
                  fit={true}
                />
              </button>
            {:else if queued?.heading}
              <span class="truncate font-semibold" translate="no">{shownName(queued.heading)}</span>
            {/if}
            <span
              class={cn(RAISED_CLASSES, "inline-flex max-w-full flex-wrap items-center gap-1.5")}
            >
              {#if !c && !item?.name}<Badge {...badgeProps(UNKNOWN_CAMPAIGN_VIEW)} />{/if}
              <Badge {...state ?? queueReasonView(item?.reason ?? QueueReason.ORDERED)} />
              <WhyBadge reasons={why.reasons} delays={why.delays} />
              {#if farmed}<Badge {...farmed} />{/if}
              {#if c && link !== LinkFacet.LINKED}<LinkBadge
                  {link}
                  problem={{ account, campaign: c, inSheet: false }}
                />{/if}
            </span>
          </span>
          <!-- ! The campaign's name opens its sheet, as its heading does: a click on it lands on the
             row's own button, so the line stays part of the row. -->
          <DetailLine
            parts={[
              c ? (subtitle ? linkMarker(0) : "") : nameText(queued?.subtitle ?? ""),
              c ? campaignDates(c.starts_at, c.ends_at) : "",
              endsAt ? campaignEnd(endsAt, ticker.now) : "",
            ]}
            live={item
              ? liveCount(item.remaining_minutes, REMAINING_DIGITS, (minutes) =>
                  t.dashboard_remaining({ minutes }),
                )
              : undefined}
            links={c && subtitle ? [{ label: subtitle, open: () => onopen(c) }] : []}
            categories={[]}
          />
          {#if c}
            <span class="mt-1 block">
              <CampaignRewardProgress {account} campaign={c} rewards={CampaignRewards.FOLDS} />
            </span>
          {/if}
        </span>
      {/snippet}
      {#snippet actions({ id, queued: item })}
        {@const c = campaignOf(account, id)}
        {@const name = c?.name ?? item?.name ?? ""}
        {@const found = c ? campaignGameOf(c) : null}
        {@const on = farm.pinned_campaign_ids.includes(id)}
        <PinButton pinned={on} onclick={() => setPinned(account, id, name, !on)} />
        {#if found}
          {@const busy = excluding === id}
          <IgnoreMenu
            game={found.game}
            excluded={gameExcludedIn(account.settings, found.game)}
            align={MenuAlign.RIGHT}
            tooltip={t.campaign_ignore()}
            onignore={() => setIgnored(account, ignoredCampaign(account, id, name), true)}
            onexclude={() => void excludeGame(found)}
          >
            {#snippet trigger(props, open)}
              <Button
                {...props}
                variant={BUTTON_VARIANTS[ButtonVariant.GHOST]}
                size={ICON_BUTTON_SIZES[ButtonSize.SM]}
                class={BUTTON_VARIANT_CLASSES[ButtonVariant.GHOST]}
                type={ButtonType.BUTTON}
                aria-label={t.campaign_ignore()}
                aria-expanded={open}
                aria-busy={busy}
                disabled={excluding !== null}
              >
                {#if busy}
                  <Spinner size={ICON_BUTTON_ICON_SIZES[ButtonSize.SM]} />
                {:else}
                  <Icon name={IconName.EYE_OFF} size={ICON_BUTTON_ICON_SIZES[ButtonSize.SM]} />
                {/if}
              </Button>
            {/snippet}
          </IgnoreMenu>
        {:else}
          <IconButton
            icon={IconName.EYE_OFF}
            label={t.queue_ignore()}
            busy={false}
            disabled={false}
            variant={ButtonVariant.GHOST}
            size={ButtonSize.SM}
            onclick={() => setIgnored(account, ignoredCampaign(account, id, name), true)}
          />
        {/if}
      {/snippet}
    </SortableList>
  </Panel>
</div>
