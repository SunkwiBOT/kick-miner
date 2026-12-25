<script lang="ts">
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import type { ChannelType } from "../../../lib/bindings/ChannelType";
  import type { StreamerSettingsType } from "../../../lib/bindings/StreamerSettingsType";
  import type { StreamerViewType } from "../../../lib/bindings/StreamerViewType";
  import { categoryArt, categoryPageUrl } from "../../../lib/catalogue/categories.utils";
  import { isLive } from "../../../lib/channels/channels.svelte";
  import { isSynced } from "../../../lib/points/follow-sync.utils";
  import { channelUrl } from "../../../platform/links";
  import { ownChannel } from "../../../lib/brands/brands.constants";
  import {
    PLATFORM_POINTS_PAUSE_HINTS,
    PLATFORM_STREAMER_BADGES,
    PLATFORM_STREAMER_FOOTERS,
  } from "../../../platform/points";
  import StreamerBalance from "../../../platform/StreamerBalance.svelte";
  import { supportChannelOf } from "../../../platform/support";
  import { PARTNERS, UPCOMING_PRODUCTS } from "../../../lib/partners.constants";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import Badge from "../../ui/Badge.svelte";
  import ChannelAvatar from "../../ui/ChannelAvatar.svelte";
  import PremiumCrown from "../../ui/PremiumCrown.svelte";
  import SupportBadge from "../../ui/SupportBadge.svelte";
  import LinkPair from "../../ui/LinkPair.svelte";
  import LinkTwin from "../../ui/LinkTwin.svelte";
  import TextLink from "../../ui/TextLink.svelte";
  import LinkText from "../../ui/LinkText.svelte";
  import Tip from "../../ui/Tip.svelte";
  import CategoryName from "../../ui/CategoryName.svelte";
  import ViewerCount from "../../ui/ViewerCount.svelte";
  import { measureNatural } from "../../ui/natural-width.utils";
  import { AvatarSize, PictureExemption, ThumbSize } from "../../ui/picture.constants";
  import { BadgeMeaning } from "../../../lib/badge-meanings.constants";
  import { BalanceAlign } from "../../ui/ui.constants";
  import { IconName } from "../../../lib/icons.constants";
  import { LinkMark, LinkSize } from "../../ui/link.constants";

  type StreamerRowPropsType = {
    account: AccountSnapshotType;
    streamer: StreamerSettingsType;
    channel: ChannelType | undefined;
    view: StreamerViewType | undefined;
    beside: boolean;
    onmeasure: (login: string, fits: boolean) => void;
  };

  let { account, streamer, channel, view, beside, onmeasure }: StreamerRowPropsType = $props();

  let rowWidth = $state(0);
  let balanceWidth = $state(0);
  let nameWidth = $state(0);
  let nameRoom = $state(0);
  let content = $state<HTMLElement>();
  let column = $state<HTMLElement>();
  let nameLine = $state<HTMLElement>();
  let metaLine = $state<HTMLElement>();

  const name = $derived(channel?.display_name ?? streamer.login);
  // ! The support channel's row wears the premium its points earn: a crown on its picture, the
  // « Support » badge, and the crowned bots that premium covers, each logo its site's link.
  const support = $derived(streamer.login === supportChannelOf(account));
  const bots = [
    ...PARTNERS.map(({ product, mark, url }) => ({ product, mark, url })),
    ...UPCOMING_PRODUCTS.map(({ product, mark }) => ({ product, mark, url: null })),
  ];
  const cut = $derived(nameWidth > nameRoom);

  // ! The list picks one placement for every row: each row reports whether its lines at their natural width and its balance fit side by side.
  $effect(() => {
    const login = streamer.login;

    void [view, channel, name];

    if (!content || !column || !nameLine || !metaLine) {
      return;
    }

    const [box, text, title, meta] = [content, column, nameLine, metaLine];
    const [room, balanceRoom] = [rowWidth, balanceWidth];

    return measureNatural([title, meta], (widths) => {
      const lines = Math.max(...widths);
      const gap = parseFloat(getComputedStyle(box).columnGap);
      const need = text.offsetLeft + lines + (balanceRoom > 0 ? gap + balanceRoom : 0);

      return () => onmeasure(login, need <= room);
    });
  });
</script>

{#snippet nameLink()}
  <TextLink
    text={name}
    target={{ url: channelUrl(streamer.login), mark: LinkMark.END }}
    size={LinkSize.MD}
  />
{/snippet}

{#snippet crownedMark(mark: string)}
  <img
    data-picture-exempt={PictureExemption.LOGO}
    src={mark}
    alt=""
    class="size-6 rounded-[4px]"
    draggable="false"
  />
  <PremiumCrown class="absolute -top-2 -right-1.5 size-3.5" />
{/snippet}

{#snippet balance(align: BalanceAlign)}
  {#if view && view.points.balance > 0}
    <StreamerBalance {view} {align} />
  {/if}
{/snippet}

<!-- ! One of our own channels' row is that brand: its name is the row, never a brand left plain. -->
<div
  class="relative flex min-w-0 flex-1 flex-col"
  data-brand={ownChannel(streamer.login)?.name}
  data-streamer-row={streamer.login}
  bind:clientWidth={rowWidth}
>
  <div class="invisible absolute flex w-max flex-col items-start" aria-hidden="true" inert>
    <span class="inline-flex items-center" bind:offsetWidth={nameWidth}>
      <LinkText text={name} mark={LinkMark.NONE} size={LinkSize.MD} fit={false} />
    </span>
    <div bind:offsetWidth={balanceWidth}>{@render balance(BalanceAlign.END)}</div>
  </div>
  <div
    class={["flex min-w-0 items-center gap-3 transition", !streamer.enabled && "grayscale"]}
    bind:this={content}
  >
    <LinkPair>
      <span class={["relative inline-flex transition", !streamer.enabled && "opacity-50"]}>
        <LinkTwin target={{ url: channelUrl(streamer.login) }} live={isLive(streamer.login)}>
          <ChannelAvatar
            url={channel?.avatar_url}
            {name}
            size={AvatarSize.LG}
            live={isLive(streamer.login)}
          />
        </LinkTwin>
        {#if support}<PremiumCrown class="absolute -top-2.5 -right-2.5 size-5 rotate-12" />{/if}
      </span>
      <div class="flex min-w-0 flex-1 flex-col gap-0.5" bind:this={column}>
        <span
          class="flex min-w-0 flex-wrap items-center gap-1.5"
          bind:clientWidth={nameRoom}
          bind:this={nameLine}
        >
          {#if cut}
            <Tip text={name}>
              {#snippet children(props)}
                <span {...props} tabindex="-1" class="inline-flex max-w-full min-w-0">
                  {@render nameLink()}
                </span>
              {/snippet}
            </Tip>
          {:else}
            {@render nameLink()}
          {/if}
          {#if channel?.live && channel.viewers !== undefined}<span class="text-xs">
              <ViewerCount count={channel.viewers} />
            </span>{/if}
          {#if view?.watching}<Badge
              text={t.streamer_watching()}
              meaning={BadgeMeaning.ACTIVE}
              icon={IconName.PLAY}
              hint={t.badge_hint_watching()}
            />{/if}
          {#if support}<SupportBadge />{/if}
          {#if isSynced(account, streamer.login)}<Badge
              text={t.follow_sync_badge()}
              meaning={BadgeMeaning.LABEL}
              icon={IconName.HEART_FILLED}
              hint={t.follow_sync_badge_hint()}
            />{/if}
          {#each PLATFORM_STREAMER_BADGES as PlatformBadge, index (index)}<PlatformBadge
              {account}
              login={streamer.login}
              {view}
            />{/each}
          {#if view?.paused}<Badge
              text={t.status_paused()}
              meaning={BadgeMeaning.PAUSED}
              icon={IconName.PAUSE}
              hint={PLATFORM_POINTS_PAUSE_HINTS[view.paused]()}
            />{/if}
        </span>
        {#if support}
          <span class="flex items-center gap-2 pt-2" data-support-bots-crowned>
            {#each bots as bot (bot.product)}
              <Tip text={bot.product}>
                {#snippet children(props)}
                  {#if bot.url}
                    <a
                      {...props}
                      href={bot.url}
                      target="_blank"
                      rel="noreferrer"
                      class="relative inline-flex transition-transform hover:scale-[1.08]"
                      aria-label={bot.product}
                    >
                      {@render crownedMark(bot.mark)}
                    </a>
                  {:else}
                    <span
                      {...props}
                      class="relative inline-flex"
                      role="img"
                      aria-label={bot.product}
                    >
                      {@render crownedMark(bot.mark)}
                    </span>
                  {/if}
                {/snippet}
              </Tip>
            {/each}
          </span>
        {/if}
        <span
          class="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-0.5 text-xs text-muted-foreground"
          bind:this={metaLine}
        >
          {#if channel?.live}
            {#if channel.category}<CategoryName
                name={channel.category.name}
                url={categoryPageUrl(channel.category.name, channel.category.slug)}
                art={categoryArt(channel.category.name, channel.category.box_art_url)}
                size={ThumbSize.XS}
              />{/if}
          {:else if !channel}
            <span class="truncate">{t.channel_points_offline_hint()}</span>
          {/if}
        </span>
        {#if !beside}{@render balance(BalanceAlign.START)}{/if}
      </div>
      {#if beside}{@render balance(BalanceAlign.END)}{/if}
    </LinkPair>
  </div>
  <!-- ! A platform's own block under the row (DropsAlerts' progress), across the row's whole width
       from the picture's edge, so the picture stays centred on the name and its details. -->
  {#each PLATFORM_STREAMER_FOOTERS as PlatformFooter, index (index)}
    <div class={["transition", !streamer.enabled && "grayscale"]}>
      <PlatformFooter {account} login={streamer.login} {view} />
    </div>
  {/each}
</div>
