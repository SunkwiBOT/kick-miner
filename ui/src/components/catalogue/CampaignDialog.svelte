<script lang="ts">
  import { ignoredRewardIds } from "../../lib/accounts/exclusions.utils";
  import { campaignChannelsText } from "../../lib/catalogue/campaign-text.utils";
  import { CommandName } from "../../lib/bindings/CommandName";
  import { campaignArtUrl, campaignEnd, categoryUrl } from "../../lib/catalogue/campaign.utils";
  import type { CampaignType } from "../../lib/bindings/CampaignType";
  import type { ChannelType } from "../../lib/bindings/ChannelType";
  import { campaignOf, catalogueCampaign } from "../../lib/catalogue/catalogue.svelte";
  import {
    campaignProgress,
    minesDrop,
    type CampaignProgressType,
  } from "../../lib/catalogue/campaign-progress.utils";
  import { ProgressState } from "../../lib/catalogue/progress.constants";
  import { setAsideLabel } from "../../lib/accounts/accounts.utils";
  import { refreshWhenBack } from "../../lib/accounts/refresh.utils";
  import { campaignDates } from "../../lib/accounts/why.utils";
  import { boxArt, number, shortDuration, shortDurationCount } from "../../lib/format.utils";
  import { BoxArtSize } from "../../lib/format.constants";
  import { followCampaignLink } from "../../lib/links/links.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { strong } from "../../lib/text.utils";
  import { siteHost } from "../../lib/site-account/site.utils";
  import { KICK_CATEGORY_URL } from "../../platform/platform.constants";
  import { setDropIgnored } from "../../lib/state/bulk.svelte";
  import { app, type CampaignSheetType } from "../../lib/state/app.svelte";
  import { run } from "../../lib/state/session";
  import { ticker } from "../../lib/state/ticker.svelte";
  import { accountEarning } from "../../lib/accounts/account-state.utils";
  import { relativeTime } from "../../lib/time/time.utils";
  import { CampaignAction, URGENT_MS } from "./catalogue.constants";
  import ActionButton from "../ui/ActionButton.svelte";
  import Badge from "../ui/Badge.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import ChannelLink from "../ui/ChannelLink.svelte";
  import ExternalButton from "../ui/ExternalButton.svelte";
  import CategoryName from "../ui/CategoryName.svelte";
  import OverflowNames from "../ui/OverflowNames.svelte";
  import RichText from "../ui/RichText.svelte";
  import Part from "../ui/Part.svelte";
  import Parts from "../ui/Parts.svelte";
  import { NAMES_SHOWN } from "../ui/name-list.constants";
  import Thumb from "../ui/Thumb.svelte";
  import { AvatarSize, PictureKind, ThumbSize } from "../ui/picture.constants";
  import { categoryArt } from "../../lib/catalogue/categories.utils";
  import { liveFirst } from "../../lib/channels/channel-list.utils";
  import { ensureChannels, knownChannels } from "../../lib/channels/channels.svelte";
  import { uniqueBy } from "../../lib/compare.utils";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { IconName } from "../../lib/icons.constants";
  import { campaignFill } from "../ui/progress-fill.utils";
  import AccountProgressList from "./AccountProgressList.svelte";
  import CampaignActions from "./CampaignActions.svelte";
  import LinkBadge from "./LinkBadge.svelte";
  import LinkNotice from "./LinkNotice.svelte";
  import { LinkFacet } from "../../lib/accounts/campaign-groups.constants";
  import { linkFacet } from "../../lib/accounts/campaign-groups.utils";
  import RewardTiles from "./RewardTiles.svelte";

  type CampaignDialogPropsType = {
    campaign: CampaignType | null;
    sheet: CampaignSheetType | null;
    onclose: () => void;
  };

  let { campaign, sheet, onclose }: CampaignDialogPropsType = $props();

  const accounts = $derived(app.snapshot?.accounts ?? []);
  const context = $derived(accounts.find((a) => a.id === sheet?.accountId) ?? null);

  let chosen = $state<string[] | null>(null);
  let claimed = $state<string[]>([]);
  let claiming = $state<string | null>(null);
  let busy = $state<CampaignAction | null>(null);

  // ! The state belongs to one opening, never to the live campaign each snapshot rebuilds.
  $effect.pre(() => {
    void sheet;
    chosen = null;
    claimed = [];
  });

  const selected = $derived(chosen ?? (context ? [context.id] : accounts.map((a) => a.id)));
  const picked = $derived(accounts.filter((a) => selected.includes(a.id)));
  const linker = $derived(picked.at(0) ?? context);

  // ! One account: the rewards show its own progress; several: the campaign itself, each account's own below.
  const view = $derived.by((): CampaignType | null => {
    if (!campaign) {
      return null;
    }

    const own = picked.length === 1 ? campaignOf(picked[0], campaign.id) : undefined;
    const shown = own ?? catalogueCampaign(campaign.id) ?? campaign;

    return {
      ...shown,
      categories: uniqueBy(shown.categories, (category) => category.name),
      allowed_channels: uniqueBy(shown.allowed_channels, (login) => login),
      live_channels: uniqueBy(shown.live_channels ?? [], (channel) => channel.login),
      drops: shown.drops.map((drop) =>
        drop.instance_id && claimed.includes(drop.instance_id) ? { ...drop, claimed: true } : drop,
      ),
    };
  });

  const actionable = $derived(view !== null && accounts.length > 0);

  const progress = $derived(
    campaign ? picked.map((account) => campaignProgress(account, campaign.id, claimed)) : [],
  );

  const ignoredDrops = $derived(picked.flatMap((a) => ignoredRewardIds(a.settings.exclusions)));

  const left = (c: CampaignType): number => new Date(c.ends_at).getTime() - ticker.now;

  const claim = async (entry: CampaignProgressType): Promise<void> => {
    claiming = entry.account.id;

    for (const instanceId of entry.ready) {
      if (
        await run({
          command: CommandName.CLAIM_DROP,
          account_id: entry.account.id,
          drop_instance_id: instanceId,
        })
      ) {
        claimed = [...claimed, instanceId];
      }
    }

    claiming = null;
  };
</script>

{#snippet actions()}
  {#if view && accounts.length}
    <CampaignActions
      campaignId={view.id}
      name={view.name}
      {selected}
      minable={progress.some((entry) => entry.minable)}
      bind:busy
      onselect={(values) => (chosen = values)}
    />
  {/if}
{/snippet}

<Dialog
  open={campaign !== null}
  title={campaign ? campaign.name : ""}
  wide={true}
  dismissible={true}
  dirty={false}
  busy={busy !== null || claiming !== null}
  closeLabel={t.common_close()}
  {onclose}
  footer={actionable ? actions : undefined}
>
  {#if view}
    {@const art = boxArt(campaignArtUrl(view), BoxArtSize.CARD)}
    {@const id = view.id}
    <div class="@container">
      <div class="flex items-start gap-4 @max-[26rem]:flex-col @max-[26rem]:items-stretch">
        <span class="block w-24 shrink-0">
          <Thumb
            src={art}
            kind={PictureKind.BOX_ART}
            size={ThumbSize.COVER}
            fallback={{ name: view.category.name }}
          />
        </span>
        <div class="flex min-w-0 flex-1 flex-col gap-2.5">
          <div class="flex flex-wrap gap-1.5">
            <Badge
              text={left(view) > 0
                ? t.campaign_time_left({
                    remainingTime: strong(shortDuration(left(view))),
                    count: shortDurationCount(left(view)),
                  })
                : t.campaign_ended()}
              meaning={left(view) <= 0
                ? BadgeMeaning.ENDED
                : left(view) < URGENT_MS
                  ? BadgeMeaning.ENDING_SOON
                  : BadgeMeaning.TIME_LEFT}
              icon={IconName.CLOCK}
            />
            <Badge
              text={t.catalogue_rewards({
                rewardCount: view.drops.length,
                formattedRewardCount: strong(number(view.drops.length)),
              })}
              meaning={BadgeMeaning.COUNT}
              icon={IconName.GIFT}
            />
            <LinkBadge
              link={linkFacet(view)}
              problem={picked.length === 1
                ? {
                    account: picked[0],
                    campaign: campaignOf(picked[0], view.id) ?? view,
                    inSheet: true,
                  }
                : undefined}
            />
            {#if view.in_inventory}<Badge
                text={t.campaigns_filter_in_progress()}
                meaning={BadgeMeaning.PENDING}
                hint={t.badge_hint_in_progress()}
              />{/if}
          </div>
          <CategoryName
            name={view.category.name}
            url={categoryUrl(view.category.name, view.category.slug)}
            art={categoryArt(view.category.name, view.category.box_art_url)}
            size={ThumbSize.XS}
          />
          <Parts class="text-hint text-muted-foreground">
            <Part><RichText text={campaignChannelsText(view)} /></Part><Part>
              <RichText text={campaignDates(view.starts_at, view.ends_at)} />
            </Part><Part><RichText text={campaignEnd(view.ends_at, ticker.now)} /></Part>
          </Parts>
          {#if view.allowed_channels.length}
            {@const liveByLogin = new Map(
              view.live_channels.map((channel) => [channel.login, channel]),
            )}
            {@const merged = liveFirst<Pick<ChannelType, "login" | "display_name" | "avatar_url">>(
              view.live_channels,
              view.allowed_channels.map((login) => ({
                login,
                display_name: knownChannels[login]?.display_name ?? login,
                avatar_url: knownChannels[login]?.avatar_url,
              })),
              (channel) => channel.login,
            )}
            <OverflowNames
              items={merged}
              shown={NAMES_SHOWN}
              title={t.list_channels_title()}
              key={(channel) => channel.login}
              words={(channel) => [channel.login, channel.display_name]}
              class="gap-x-4 gap-y-2 text-hint"
              itemClass="min-w-0"
              onshow={(names) =>
                ensureChannels(
                  names.filter((channel) => !liveByLogin.has(channel.login)).map((c) => c.login),
                )}
            >
              {#snippet item(channel)}
                <ChannelLink
                  login={channel.login}
                  name={channel.display_name}
                  avatar={channel.avatar_url}
                  size={AvatarSize.SM}
                  live={liveByLogin.has(channel.login)}
                />
              {/snippet}
            </OverflowNames>
            {#if (view.live_channels ?? []).length > 0 && view.live_channels_read_at}
              <span class="text-hint text-muted-foreground">
                <RichText
                  text={t.live_channels_updated({
                    time: strong(relativeTime(view.live_channels_read_at, ticker.now)),
                  })}
                />
              </span>
            {/if}
          {:else}
            {#if view.categories.length > 1}
              <OverflowNames
                items={view.categories}
                shown={NAMES_SHOWN}
                title={t.list_categories_title()}
                key={(category) => category.name}
                words={(category) => [category.name]}
                class="gap-x-4 gap-y-2 text-hint"
                itemClass="min-w-0"
              >
                {#snippet item(category)}
                  <CategoryName
                    name={category.name}
                    url={categoryUrl(category.name, category.slug)}
                    art={categoryArt(category.name, category.box_art_url)}
                    size={ThumbSize.XS}
                  />
                {/snippet}
              </OverflowNames>
            {/if}
            <div class="flex flex-col gap-1">
              <span class="text-hint font-semibold text-muted-foreground">
                {t.live_channels_title()}
              </span>
              {#if (view.live_channels ?? []).length > 0}
                <OverflowNames
                  items={view.live_channels}
                  shown={NAMES_SHOWN}
                  title={t.live_channels_title()}
                  key={(channel) => channel.login}
                  words={(channel) => [channel.login, channel.display_name]}
                  class="gap-x-4 gap-y-2 text-hint"
                  itemClass="min-w-0"
                >
                  {#snippet item(channel)}
                    <ChannelLink
                      login={channel.login}
                      name={channel.display_name ?? channel.login}
                      avatar={channel.avatar_url}
                      size={AvatarSize.SM}
                      live={true}
                    />
                  {/snippet}
                </OverflowNames>
                {#if view.live_channels_read_at}
                  <span class="text-hint text-muted-foreground">
                    <RichText
                      text={t.live_channels_updated({
                        time: strong(relativeTime(view.live_channels_read_at, ticker.now)),
                      })}
                    />
                  </span>
                {/if}
              {:else}
                <span class="text-hint text-muted-foreground">{t.live_channels_empty()}</span>
              {/if}
            </div>
          {/if}
          {#each picked as account (account.id)}
            {@const own = campaignOf(account, view.id)}
            {#if own}<LinkNotice {account} campaign={own} />{/if}
          {/each}
          <div class="flex flex-wrap gap-2">
            {#if view.connect_url && view.linked !== true}
              {@const link = view.connect_url}
              <ExternalButton
                url={link}
                follow={(event, linkUrl) =>
                  followCampaignLink(event, linker?.id ?? "", id, linkUrl)}
                label={t.campaign_link_game()}
                variant={ButtonVariant.PRIMARY}
                size={ButtonSize.SM}
                icon={IconName.LINK}
                onfollow={linker ? () => linker && refreshWhenBack(linker.id) : undefined}
              />
            {/if}
            {#if view.web_url}
              {@const webUrl = view.web_url}
              <ExternalButton
                url={webUrl}
                label={t.campaign_view_details()}
                ariaLabel={t.campaign_view_details_web({ domain: siteHost() })}
                variant={ButtonVariant.OUTLINE}
                size={ButtonSize.SM}
                icon={IconName.GLOBE}
              />
            {/if}
            {#if view.category.slug}
              {@const slug = view.category.slug}
              <ExternalButton
                url={`${KICK_CATEGORY_URL}/${slug}`}
                label={t.campaign_view_category()}
                variant={ButtonVariant.OUTLINE}
                size={ButtonSize.SM}
                icon={IconName.TV}
              />
            {/if}
          </div>
        </div>
      </div>
    </div>
    <RewardTiles
      campaign={view}
      highlight={sheet?.dropId ?? null}
      ignored={ignoredDrops}
      onignore={selected.length
        ? (drop, ignored) => setDropIgnored(selected, view, drop, ignored)
        : undefined}
      mined={(drop) => picked.some((a) => accountEarning(a, ticker.now) && minesDrop(a, drop))}
    />
    {#if progress.length > 0}
      <AccountProgressList entries={progress} fill={campaignFill(view)}>
        {#snippet tags(entry)}
          {#if linkFacet(view, entry.linked) !== LinkFacet.LINKED}<LinkBadge
              link={linkFacet(view, entry.linked)}
              problem={{
                account: entry.account,
                campaign: campaignOf(entry.account, view.id) ?? view,
                inSheet: true,
              }}
            />{/if}
          {#if entry.state === ProgressState.SET_ASIDE && entry.setAsideUntil}
            <Badge
              text={setAsideLabel(entry.setAsideUntil, ticker.now)}
              meaning={BadgeMeaning.ATTENTION}
            />
          {/if}
        {/snippet}
        {#snippet action(entry)}
          {#if entry.ready.length > 0}
            <ActionButton
              icon={IconName.GIFT}
              label={entry.ready.length > 1 ? t.inventory_claim_all() : t.reward_claim()}
              busyLabel={t.campaign_claiming()}
              busy={claiming === entry.account.id}
              disabled={claiming !== null}
              reason={entry.linked === false ? t.badge_hint_not_linked() : undefined}
              variant={ButtonVariant.PRIMARY}
              size={ButtonSize.SM}
              type={ButtonType.BUTTON}
              onclick={() => claim(entry)}
              class="ml-auto"
            />
          {/if}
        {/snippet}
      </AccountProgressList>
    {/if}
  {/if}
</Dialog>
