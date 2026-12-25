<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import {
    farmOrder,
    queueLines,
    QueueLineKind,
    type QueueLineType,
    skippedCampaigns,
  } from "../../../lib/accounts/farm-order.utils";
  import { CampaignState } from "../../../lib/accounts/campaign-groups.constants";
  import { leftOutCampaigns } from "../../../lib/accounts/campaign-groups.utils";
  import { ignoredCampaignIds } from "../../../lib/accounts/exclusions.utils";
  import { skippedList, skippedOpen } from "../../../lib/accounts/skipped-shown.svelte";
  import { followFarm } from "../../../lib/accounts/reward-folds.svelte";
  import {
    reorderWithin,
    resetQueue,
    setIgnored,
    setPinned,
  } from "../../../lib/accounts/drops-edits.utils";
  import { ignoredCampaign, queuedView } from "../../../lib/accounts/drops.utils";
  import {
    type CampaignGameType,
    campaignGameOf,
    excludeGamesIn,
    gameExcludedIn,
  } from "../../../lib/accounts/game-exclusion.utils";
  import { campaignOf, campaignsOf } from "../../../lib/catalogue/catalogue.svelte";
  import { accountUnread } from "../../../lib/accounts/places.utils";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import { PLATFORM_PLACES } from "../../../platform/page-views";
  import type { CampaignType } from "../../../lib/bindings/CampaignType";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { changeAccounts, gamesChange } from "../../../lib/state/bulk.svelte";
  import { linkMarker, type TextLinkType } from "../../../lib/text.utils";
  import { openFarmRows } from "../../../lib/accounts/farm-switches";
  import TextButton from "../../ui/TextButton.svelte";
  import PinnedRulesNotice from "../../PinnedRulesNotice.svelte";
  import Icon from "../../ui/Icon.svelte";
  import IconButton from "../../ui/IconButton.svelte";
  import Panel from "../../ui/Panel.svelte";
  import SortableList from "../../ui/SortableList.svelte";
  import Spinner from "../../ui/Spinner.svelte";
  import {
    BUTTON_VARIANT_CLASSES,
    BUTTON_VARIANTS,
    ButtonSize,
    ButtonType,
    ButtonVariant,
    ICON_BUTTON_ICON_SIZES,
    ICON_BUTTON_SIZES,
  } from "../../ui/button.constants";
  import { IconName } from "../../../lib/icons.constants";
  import { MenuAlign } from "../../ui/menu.constants";
  import IgnoreMenu from "../../catalogue/IgnoreMenu.svelte";
  import PinButton from "../farm/PinButton.svelte";
  import QueueCampaign from "../QueueCampaign.svelte";
  import SkippedFold from "./SkippedFold.svelte";
  import SkippedToggle from "./SkippedToggle.svelte";

  type DropsOrderTabPropsType = {
    account: AccountSnapshotType;
    onopen: (campaign: CampaignType) => void;
  };

  let { account, onopen }: DropsOrderTabPropsType = $props();

  // ! What a pin overrides: the row that keeps the campaign out, never an exclusion nor a wait.
  const PIN_TAKES: ReadonlySet<CampaignState> = new Set([
    CampaignState.NOT_PINNED,
    CampaignState.NOT_LINKED,
    CampaignState.ROW_OFF,
  ]);

  const farm = $derived(account.settings.farm);

  const order = $derived(farmOrder(account));
  const leftOut = $derived(leftOutCampaigns(account, campaignsOf(account)));
  const orderLinks = $derived<TextLinkType[]>([
    { label: t.farm_order_title(), open: () => openFarmRows(account.id) },
  ]);
  const skipped = $derived(skippedCampaigns(account, order, leftOut));

  const lines = $derived(
    queueLines(order, skippedList.shown ? skipped : null, (id) => skippedOpen(account, id)),
  );
  const ignored = $derived(new Set(ignoredCampaignIds(account.settings.exclusions)));

  $effect.pre(() => followFarm(account));

  const nameOf = (line: QueueLineType): string => {
    switch (line.kind) {
      case QueueLineKind.FOLD:
        return t.queue_skipped();
      case QueueLineKind.SKIPPED:
        return line.entry.campaign.name;
      default:
        return (
          campaignOf(account, line.id)?.name ?? (line.queued ? queuedView(line.queued).heading : "")
        );
    }
  };

  let excluding = $state<string | null>(null);

  const excludeGame = async (found: CampaignGameType): Promise<void> => {
    excluding = found.campaignId;
    await changeAccounts([account.id], gamesChange([found.game]), (settings) =>
      excludeGamesIn(settings, [found]),
    );
    excluding = null;
  };
</script>

{#snippet foldLine(line: QueueLineType)}
  {#if line.kind === QueueLineKind.FOLD}<SkippedFold {account} fold={line} leadClass="w-7" />{/if}
{/snippet}

<div class="flex flex-col gap-4">
  <PinnedRulesNotice accounts={[account]} />
  <Panel
    title={t.queue_title()}
    description={t.queue_hint({ setting: linkMarker(0) })}
    descriptionLinks={orderLinks}
  >
    {#snippet actions()}
      <SkippedToggle count={skipped.count} />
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
      items={lines}
      key={(line) => line.id}
      name={(line) => nameOf(line)}
      empty={accountUnread(account, PLATFORM_PLACES) ?? t.queue_empty({ setting: linkMarker(0) })}
      emptyLinks={orderLinks}
      upLabel={t.common_up()}
      downLabel={t.common_down()}
      actionsInLine={true}
      aside={{
        holds: (line) => line.kind !== QueueLineKind.CAMPAIGN,
        whole: (line) => line.kind === QueueLineKind.FOLD,
        line: foldLine,
      }}
      onreorder={(items, moved) =>
        reorderWithin(
          account,
          items.map((entry) => entry.id),
          moved.id,
        )}
    >
      {#snippet row(line)}
        {#if line.kind === QueueLineKind.SKIPPED}
          <QueueCampaign
            {account}
            id={line.id}
            queued={null}
            left={line.entry}
            skipped={true}
            {onopen}
          />
        {:else if line.kind === QueueLineKind.CAMPAIGN}
          <QueueCampaign
            {account}
            id={line.id}
            queued={line.queued}
            left={line.queued ? undefined : leftOut.get(line.id)}
            {onopen}
          />
        {/if}
      {/snippet}
      {#snippet actions(line)}
        {@const { id } = line}
        {@const c = campaignOf(account, id)}
        {@const name = nameOf(line)}
        {@const found = c ? campaignGameOf(c) : null}
        {@const on = farm.pinned_campaign_ids.includes(id)}
        {#if on || line.kind !== QueueLineKind.SKIPPED || PIN_TAKES.has(line.entry.state)}
          <PinButton pinned={on} onclick={() => setPinned(account, id, name, !on)} />
        {/if}
        {#if line.kind === QueueLineKind.SKIPPED}
          {#if ignored.has(id)}
            <IconButton
              icon={IconName.EYE}
              label={t.ignored_restore()}
              busy={false}
              disabled={false}
              variant={ButtonVariant.GHOST}
              size={ButtonSize.SM}
              onclick={() => setIgnored(account, ignoredCampaign(account, id, name), false)}
            />
          {/if}
        {:else if found}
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
