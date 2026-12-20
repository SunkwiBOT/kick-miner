<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { cn } from "$lib/utils";
  import {
    linkNotice,
    queueReasonView,
    queueStateView,
  } from "../../../lib/accounts/campaign-states.utils";
  import { miningOrder, reorderBy } from "../../../lib/accounts/changes.utils";
  import {
    reorderWithin,
    resetQueue,
    setIgnored,
    setPinned,
  } from "../../../lib/accounts/drops-edits.utils";
  import { ignoredCampaign, queueProgress, queuedView } from "../../../lib/accounts/drops.utils";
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
  import {
    campaignArtUrl,
    campaignEnd,
    campaignHeading,
    campaignSubtitle,
  } from "../../../lib/catalogue/campaign.utils";
  import { BoxArtSize } from "../../../lib/format.constants";
  import { boxArt, formatPercent } from "../../../lib/format.utils";
  import { shownName, t } from "../../../lib/i18n/i18n.svelte";
  import { changeAccounts, gamesChange } from "../../../lib/state/bulk.svelte";
  import { ticker } from "../../../lib/state/ticker.svelte";
  import { accountEarning } from "../../../lib/accounts/account-state.utils";
  import { minesCampaign } from "../../../lib/catalogue/campaign-progress.utils";
  import { nameText, strong } from "../../../lib/text.utils";
  import { queueWhy } from "../../../lib/accounts/why.utils";
  import TextButton from "../../ui/TextButton.svelte";
  import WhyBadge from "../WhyBadge.svelte";
  import LinkBadge from "../../catalogue/LinkBadge.svelte";
  import LinkNotice from "../../catalogue/LinkNotice.svelte";
  import { LinkFacet } from "../../../lib/accounts/campaign-groups.constants";
  import { linkFacet } from "../../../lib/accounts/campaign-groups.utils";
  import Badge from "../../ui/Badge.svelte";
  import DetailLine from "../../ui/DetailLine.svelte";
  import Icon from "../../ui/Icon.svelte";
  import IconButton from "../../ui/IconButton.svelte";
  import LinkText from "../../ui/LinkText.svelte";
  import Panel from "../../ui/Panel.svelte";
  import ProgressLine from "../../ui/ProgressLine.svelte";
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
  import { campaignFill } from "../../ui/progress-fill.utils";
  import {
    ProgressLayout,
    RAISED_CLASSES,
    STRETCHED_BUTTON_CLASSES,
    dropLook,
  } from "../../ui/ui.constants";
  import IgnoreMenu from "../../catalogue/IgnoreMenu.svelte";
  import PinButton from "../farm/PinButton.svelte";
  import { farmedForView } from "../../../platform/campaign-views";

  type DropsOrderTabPropsType = {
    account: AccountSnapshotType;
    onopen: (campaign: CampaignType) => void;
  };

  let { account, onopen }: DropsOrderTabPropsType = $props();

  const farm = $derived(account.settings.farm);

  const queue = $derived(
    reorderBy(account.queue, (item) => item.campaign_id, miningOrder(account.settings, account)),
  );

  let excluding = $state<string | null>(null);

  const excludeGame = async (found: CampaignGameType): Promise<void> => {
    excluding = found.campaignId;
    await changeAccounts([account.id], gamesChange([found.game]), (settings) =>
      excludeGamesIn(settings, [found]),
    );
    excluding = null;
  };
</script>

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
    items={queue}
    key={(item) => item.campaign_id}
    name={(item) => campaignOf(account, item.campaign_id)?.name ?? queuedView(item).heading}
    empty={t.queue_empty()}
    upLabel={t.common_up()}
    downLabel={t.common_down()}
    onreorder={(items, moved) =>
      reorderWithin(
        account,
        items.map((item) => item.campaign_id),
        moved.campaign_id,
      )}
  >
    {#snippet row(item)}
      {@const c = campaignOf(account, item.campaign_id)}
      {@const queued = queuedView(item)}
      {@const farmed = farmedForView(item)}
      {@const done = queueProgress(account, item.campaign_id)}
      {@const why = queueWhy(item, queueStateView(account, item, ticker.now))}
      <Thumb
        src={boxArt(c ? campaignArtUrl(c) : queued.art, BoxArtSize.ROW)}
        kind={PictureKind.BOX_ART}
        size={ThumbSize.XL}
        fallback={{ name: c ? c.category.name : queued.heading }}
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
          {:else if queued.heading}
            <span class="truncate font-semibold" translate="no">{shownName(queued.heading)}</span>
          {/if}
          <span class={cn(RAISED_CLASSES, "inline-flex max-w-full flex-wrap items-center gap-1.5")}>
            {#if !c && !item.name}<Badge {...badgeProps(UNKNOWN_CAMPAIGN_VIEW)} />{/if}
            <Badge {...queueStateView(account, item, ticker.now) ?? queueReasonView(item.reason)} />
            <WhyBadge title={t.overview_why_campaign()} reasons={why.reasons} delays={why.delays} />
            {#if farmed}<Badge {...farmed} />{/if}
            {#if c && linkFacet(c, item.linked) !== LinkFacet.LINKED}<LinkBadge
                link={linkFacet(c, item.linked)}
              />{/if}
          </span>
        </span>
        <DetailLine
          parts={[
            nameText(c ? campaignSubtitle(c) : queued.subtitle),
            t.dashboard_remaining({ minutes: strong(item.remaining_minutes) }),
            campaignEnd(item.ends_at, ticker.now),
          ]}
          categories={[]}
        />
        <span class="mt-1 block">
          <ProgressLine
            current={done}
            required={100}
            label={strong(formatPercent(done))}
            layout={ProgressLayout.BESIDE}
            look={dropLook(
              accountEarning(account, ticker.now) && minesCampaign(account, item.campaign_id),
            )}
            fill={campaignFill(c)}
          />
        </span>
        {#if c && linkNotice(account, c)}
          <span class={cn(RAISED_CLASSES, "mt-2 block")}>
            <LinkNotice {account} campaign={c} />
          </span>
        {/if}
      </span>
    {/snippet}
    {#snippet actions(item)}
      {@const c = campaignOf(account, item.campaign_id)}
      {@const found = c ? campaignGameOf(c) : null}
      {@const on = farm.pinned_campaign_ids.includes(item.campaign_id)}
      <PinButton
        pinned={on}
        onclick={() => setPinned(account, item.campaign_id, c?.name ?? item.name, !on)}
      />
      {#if found}
        {@const busy = excluding === item.campaign_id}
        <IgnoreMenu
          game={found.game}
          excluded={gameExcludedIn(account.settings, found.game)}
          align={MenuAlign.RIGHT}
          tooltip={t.campaign_ignore()}
          onignore={() =>
            setIgnored(account, ignoredCampaign(account, item.campaign_id, item.name), true)}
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
          onclick={() =>
            setIgnored(account, ignoredCampaign(account, item.campaign_id, item.name), true)}
        />
      {/if}
    {/snippet}
  </SortableList>
</Panel>
