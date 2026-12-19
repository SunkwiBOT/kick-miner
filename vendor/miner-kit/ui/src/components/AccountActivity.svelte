<script lang="ts">
  import type { Snippet } from "svelte";
  import { campaignOwnArt, campaignSubtitle } from "../lib/catalogue/campaign.utils";
  import type { PointsReason } from "../lib/bindings/PointsReason";
  import ChannelAvatar from "./ui/ChannelAvatar.svelte";
  import type { AccountSnapshotType } from "../lib/bindings/AccountSnapshotType";
  import type { CampaignType } from "../lib/bindings/CampaignType";
  import { campaignOf } from "../lib/catalogue/catalogue.svelte";
  import { categoryArt, categoryPageUrl } from "../lib/catalogue/categories.utils";
  import { MinerKind } from "../lib/bindings/MinerKind";
  import { SlotPurposeKind } from "../lib/bindings/SlotPurposeKind";
  import { channelUrl } from "../platform/links";
  import { BoxArtSize } from "../lib/format.constants";
  import { boxArt } from "../lib/format.utils";
  import { shownName, t } from "../lib/i18n/i18n.svelte";
  import { strong } from "../lib/text.utils";
  import { openCampaignSheet } from "../lib/state/sheets";
  import { formatClock } from "../lib/time/time.utils";
  import { slotLastMinute, slotSegments } from "../platform/accounts";
  import AccountSlotsNotice from "./AccountSlotsNotice.svelte";
  import DropRewardBox from "./DropRewardBox.svelte";
  import CampaignRewardBars from "./account/CampaignRewardBars.svelte";
  import Part from "./ui/Part.svelte";
  import Parts from "./ui/Parts.svelte";
  import RichText from "./ui/RichText.svelte";
  import TextLink from "./ui/TextLink.svelte";
  import CategoryName from "./ui/CategoryName.svelte";
  import LinkPair from "./ui/LinkPair.svelte";
  import LinkTwin from "./ui/LinkTwin.svelte";
  import PointsBalance from "./ui/PointsBalance.svelte";
  import MiningBadge from "./ui/MiningBadge.svelte";
  import PointsReasonBadge from "./ui/PointsReasonBadge.svelte";
  import Thumb from "./ui/Thumb.svelte";
  import ViewerCount from "./ui/ViewerCount.svelte";
  import { AvatarSize, PictureKind, ThumbSize } from "./ui/picture.constants";
  import { BalanceAlign } from "./ui/ui.constants";
  import { LinkMark, LinkSize } from "./ui/link.constants";
  import type { SlotViewType } from "../lib/bindings/SlotViewType";

  // ! `slots`: the watched streams shown (one place of the overview, or all of them); `notice`:
  // what the places say under them; `details`: what a page adds under a campaign's name;
  // `allRewards`: every reward of the farmed campaign with its bar, not only the one in progress.
  type AccountActivityPropsType = {
    account: AccountSnapshotType;
    slots: SlotViewType[];
    notice: boolean;
    details: Snippet<[CampaignType]> | null;
    allRewards: boolean;
  };

  let { account, slots, notice, details, allRewards }: AccountActivityPropsType = $props();
</script>

{#snippet watched(slot: SlotViewType)}
  {@const lastMinute = slotLastMinute(slot)}
  {@const segments = slotSegments(slot)}
  <Parts class="text-xs text-muted-foreground">
    <Part>
      <RichText text={t.dashboard_watching_since({ sinceTime: strong(formatClock(slot.since)) })} />
    </Part>{#if lastMinute}<Part><RichText text={lastMinute} /></Part>{/if}{#if segments}<Part>
        <RichText text={segments} />
      </Part>{/if}
  </Parts>
{/snippet}

{#snippet points(reason: PointsReason | null)}
  <span class="flex flex-wrap gap-1.5">
    <MiningBadge kind={MinerKind.POINTS} />{#if reason}<PointsReasonBadge {reason} />{/if}
  </span>
{/snippet}

{#snippet streamer(slot: SlotViewType)}
  <!-- ! The stream pinned to a Drop's card keeps its viewer count under its name, the one place
       where it does not sit right of it. -->
  <span
    class="flex max-w-[45cqi] shrink-0 flex-col items-end gap-1.5 text-right"
    data-slot="drop-stream"
  >
    <LinkPair>
      <LinkTwin target={{ url: channelUrl(slot.channel.login) }} live={slot.channel.live}>
        <ChannelAvatar
          url={slot.channel.avatar_url}
          name={slot.channel.display_name}
          size={AvatarSize.LG}
          live={slot.channel.live}
        />
      </LinkTwin>
      <span class="flex max-w-full flex-col items-end gap-0.5">
        <TextLink
          text={slot.channel.display_name}
          target={{ url: channelUrl(slot.channel.login), mark: LinkMark.START }}
          size={LinkSize.MD}
        />
        {#if slot.channel.viewers !== undefined}<ViewerCount count={slot.channel.viewers} />{/if}
      </span>
    </LinkPair>
  </span>
{/snippet}

{#each slots as slot (slot.channel.id + slot.purpose.kind)}
  {#if slot.drop}
    {@const progress = slot.drop}
    {@const c = campaignOf(account, progress.campaign_id)}
    {#snippet art()}
      <Thumb
        src={boxArt(c ? campaignOwnArt(c) : undefined, BoxArtSize.ACTIVITY)}
        kind={PictureKind.BOX_ART}
        size={ThumbSize.XL}
        fallback={{ name: c?.name ?? progress.category }}
      />
    {/snippet}
    {#snippet subtitle()}
      {#if !c || campaignSubtitle(c)}<span
          class="truncate text-hint text-muted-foreground"
          translate="no"
        >
          {shownName(progress.campaign_name)}
        </span>{/if}
    {/snippet}
    <div
      class="@container grid grid-cols-[auto_minmax(0,1fr)_auto] items-start gap-x-3.5 gap-y-1.5 border-b px-5 py-4 last:border-b-0"
    >
      {#if c}
        {@const known = c}
        {@const openSheet = () => openCampaignSheet(known, account.id)}
        <LinkPair>
          <LinkTwin target={{ open: openSheet }} live={false}>{@render art()}</LinkTwin>
          <div class="flex min-w-0 flex-col gap-1.5">
            <span class="flex"><MiningBadge kind={slot.miner} /></span>
            <span class="flex min-w-0 flex-col">
              <TextLink text={known.name} target={{ open: openSheet }} size={LinkSize.MD} />
              <!-- ! The campaign's own name just took the heading: its game shows once, here. -->
              {#if known.category.name}
                <span class="text-xs" data-now-category>
                  <CategoryName
                    name={known.category.name}
                    url={categoryPageUrl(known.category.name, known.category.slug)}
                    art={categoryArt(known.category.name, known.category.box_art_url)}
                    size={ThumbSize.XS}
                  />
                </span>
              {/if}
            </span>
            {@render details?.(known)}
          </div>
        </LinkPair>
      {:else}
        <span class="shrink-0">{@render art()}</span>
        <div class="flex min-w-0 flex-col gap-1.5">
          <span class="flex"><MiningBadge kind={slot.miner} /></span>
          <span class="flex min-w-0 flex-col">
            <CategoryName
              name={progress.category}
              url={categoryPageUrl(progress.category, undefined)}
              art={categoryArt(progress.category, undefined)}
              size={ThumbSize.XS}
            />
            {@render subtitle()}
          </span>
        </div>
      {/if}
      {@render streamer(slot)}
      <div class="col-span-3 flex min-w-0 flex-col gap-1.5">
        {@render watched(slot)}
        {#if c && allRewards}
          <CampaignRewardBars {account} campaign={c} />
        {:else}
          <DropRewardBox
            {account}
            {progress}
            miner={slot.miner}
            campaignName={false}
            disabled={false}
          />
        {/if}
      </div>
    </div>
  {:else}
    <div
      class="grid grid-cols-[auto_minmax(0,1fr)_auto] items-start gap-x-3.5 gap-y-1.5 border-b px-5 py-4 last:border-b-0"
    >
      <LinkPair>
        <LinkTwin target={{ url: channelUrl(slot.channel.login) }} live={slot.channel.live}>
          <ChannelAvatar
            url={slot.channel.avatar_url}
            name={slot.channel.display_name}
            size={AvatarSize.LG}
            live={slot.channel.live}
          />
        </LinkTwin>
        <div class="flex min-w-0 flex-col gap-1">
          {@render points(
            slot.purpose.kind === SlotPurposeKind.POINTS ? slot.purpose.reason : null,
          )}
          <!-- ! One line, the name with its viewers right of it · the category, wrapping between the
               parts only when the card has no room: the count never leaves its name's line. -->
          <span class="contents" data-slot="streamer-meta">
            <Parts class="text-hint text-muted-foreground">
              <Part class="flex min-w-0 items-center gap-1.5">
                <TextLink
                  text={slot.channel.display_name}
                  target={{ url: channelUrl(slot.channel.login), mark: LinkMark.END }}
                  size={LinkSize.MD}
                />
                {#if slot.channel.viewers !== undefined}<ViewerCount
                    count={slot.channel.viewers}
                  />{/if}
              </Part>{#if slot.channel.category}<Part class="flex min-w-0 items-center">
                  <CategoryName
                    name={slot.channel.category.name}
                    url={categoryPageUrl(slot.channel.category.name, slot.channel.category.slug)}
                    art={categoryArt(slot.channel.category.name, slot.channel.category.box_art_url)}
                    size={ThumbSize.XS}
                  />
                </Part>{/if}
            </Parts>
          </span>
        </div>
      </LinkPair>
      {#if slot.points}
        <PointsBalance
          balance={slot.points.balance}
          earned={slot.points.earned_session}
          align={BalanceAlign.END}
        />
      {:else}<span></span>{/if}
      <div class="col-span-3 min-w-0">{@render watched(slot)}</div>
    </div>
  {/if}
{/each}

{#if notice}
  <div
    class="flex flex-wrap items-center gap-2.5 px-5 py-4 text-hint text-muted-foreground empty:hidden"
  >
    <AccountSlotsNotice {account} />
  </div>
{/if}
