<script lang="ts">
  import { cn } from "$lib/utils";
  import type { DropProgressViewType } from "../lib/bindings/DropProgressViewType";
  import type { AccountSnapshotType } from "../lib/bindings/AccountSnapshotType";
  import type { SlotViewType } from "../lib/bindings/SlotViewType";
  import { campaignOwnArt, campaignSubtitle } from "../lib/catalogue/campaign.utils";
  import { campaignArtShape } from "../lib/catalogue/campaign-picture.utils";
  import { accountEarning } from "../lib/accounts/account-state.utils";
  import { campaignOf } from "../lib/catalogue/catalogue.svelte";
  import { MINER_MEANINGS } from "../lib/events/events.constants";
  import { ticker } from "../lib/state/ticker.svelte";
  import { meaningFill } from "./ui/progress-fill.utils";
  import { categoryArt, categoryPageUrl } from "../lib/catalogue/categories.utils";
  import { BoxArtSize } from "../lib/format.constants";
  import { boxArt } from "../lib/format.utils";
  import { shownName } from "../lib/i18n/i18n.svelte";
  import { openCampaignSheet } from "../lib/state/sheets";
  import DropStream from "./DropStream.svelte";
  import SlotWatched from "./SlotWatched.svelte";
  import CampaignNowWhy from "./account/CampaignNowWhy.svelte";
  import CampaignRewardProgress from "./account/CampaignRewardProgress.svelte";
  import RewardRow from "./account/RewardRow.svelte";
  import type { CampaignRewards } from "./account/campaign-rewards.constants";
  import CategoryName from "./ui/CategoryName.svelte";
  import LinkPair from "./ui/LinkPair.svelte";
  import LinkTwin from "./ui/LinkTwin.svelte";
  import MiningBadge from "./ui/MiningBadge.svelte";
  import TextLink from "./ui/TextLink.svelte";
  import Thumb from "./ui/Thumb.svelte";
  import { LinkSize } from "./ui/link.constants";
  import { ThumbSize } from "./ui/picture.constants";

  // ! The Drop a slot farms, as the account's « Now » block shows it: its campaign (picture, name,
  // game, why it is farmed, dates), the stream earning it on the right edge, how long it has been
  // watched, then the campaign's bar with what `rewards` asks under it. An unknown campaign shows
  // its reward's row instead. `progress`: the slot's Drop.
  type DropNowPropsType = {
    account: AccountSnapshotType;
    slot: SlotViewType;
    progress: DropProgressViewType;
    rewards: CampaignRewards;
    class?: string;
  };

  let { account, slot, progress, rewards, class: className }: DropNowPropsType = $props();

  const c = $derived(campaignOf(account, progress.campaign_id));
</script>

{#snippet art()}
  <Thumb
    src={boxArt(c ? campaignOwnArt(c) : undefined, BoxArtSize.ACTIVITY)}
    {...campaignArtShape(c, ThumbSize.XL)}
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
  class={cn(
    "@container grid grid-cols-[auto_minmax(0,1fr)_auto] items-start gap-x-3.5 gap-y-1.5",
    className,
  )}
  data-drop-now={progress.campaign_id}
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
          {:else if campaignSubtitle(known)}
            <span class="text-xs text-muted-foreground" data-now-subtitle>
              {campaignSubtitle(known)}
            </span>
          {/if}
        </span>
        <CampaignNowWhy {account} campaign={known} />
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
  <DropStream channel={slot.channel} />
  <div class="col-span-3 flex min-w-0 flex-col gap-1.5">
    <SlotWatched {slot} />
    {#if c}
      <CampaignRewardProgress {account} campaign={c} {rewards} />
    {:else}
      <RewardRow
        id={progress.drop_id}
        name={progress.drop_name}
        image={progress.image_url}
        imageName={progress.drop_name}
        kind={undefined}
        count={{
          current: Math.min(progress.current_minutes, progress.required_minutes),
          required: progress.required_minutes,
          label: undefined,
        }}
        farmed={accountEarning(account, ticker.now)}
        fill={meaningFill(MINER_MEANINGS[slot.miner])}
        open={null}
      />
    {/if}
  </div>
</div>
