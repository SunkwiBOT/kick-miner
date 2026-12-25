<script lang="ts">
  import type { PointsReason } from "../lib/bindings/PointsReason";
  import ChannelAvatar from "./ui/ChannelAvatar.svelte";
  import type { AccountSnapshotType } from "../lib/bindings/AccountSnapshotType";
  import { categoryArt, categoryPageUrl } from "../lib/catalogue/categories.utils";
  import { MinerKind } from "../lib/bindings/MinerKind";
  import { SlotPurposeKind } from "../lib/bindings/SlotPurposeKind";
  import { channelUrl } from "../platform/links";
  import AccountSlotsNotice from "./AccountSlotsNotice.svelte";
  import DropNow from "./DropNow.svelte";
  import SlotWatched from "./SlotWatched.svelte";
  import type { CampaignRewards } from "./account/campaign-rewards.constants";
  import TextLink from "./ui/TextLink.svelte";
  import CategoryName from "./ui/CategoryName.svelte";
  import LinkPair from "./ui/LinkPair.svelte";
  import LinkTwin from "./ui/LinkTwin.svelte";
  import PointsBalance from "./ui/PointsBalance.svelte";
  import MiningBadge from "./ui/MiningBadge.svelte";
  import PointsReasonBadge from "./ui/PointsReasonBadge.svelte";
  import ViewerCount from "./ui/ViewerCount.svelte";
  import { AvatarSize, ThumbSize } from "./ui/picture.constants";
  import { BalanceAlign } from "./ui/ui.constants";
  import { LinkMark, LinkSize } from "./ui/link.constants";
  import type { SlotViewType } from "../lib/bindings/SlotViewType";

  // ! `slots`: the watched streams shown (one place of the overview, or all of them); `notice`:
  // what the places say under them; `rewards`: what the farmed campaign's bar shows under it.
  type AccountActivityPropsType = {
    account: AccountSnapshotType;
    slots: SlotViewType[];
    notice: boolean;
    rewards: CampaignRewards;
  };

  let { account, slots, notice, rewards }: AccountActivityPropsType = $props();
</script>

{#snippet points(reason: PointsReason | null)}
  <span class="flex flex-wrap gap-1.5">
    <MiningBadge kind={MinerKind.POINTS} />{#if reason}<PointsReasonBadge {reason} />{/if}
  </span>
{/snippet}

{#each slots as slot (slot.channel.id + slot.purpose.kind)}
  {#if slot.drop}
    <DropNow
      {account}
      {slot}
      progress={slot.drop}
      {rewards}
      class="border-b px-5 py-4 last:border-b-0"
    />
  {:else}
    <div class="@container border-b px-5 py-4 last:border-b-0">
      <div
        class="grid grid-cols-[auto_minmax(0,1fr)] items-start gap-x-3.5 gap-y-1.5 @sm:grid-cols-[auto_minmax(0,1fr)_auto]"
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
            <!-- ! One line, the name with its viewers right of it then the category, wrapping between
                 the two only when the card has no room: the count never leaves its name's line, and
                 keeps the room of a longer one, so no « · » follows it. -->
            <span class="contents" data-slot="streamer-meta">
              <span
                class="flex min-w-0 flex-wrap items-center gap-x-3 text-hint text-muted-foreground"
              >
                <span class="flex min-w-0 items-center gap-1.5">
                  <TextLink
                    text={slot.channel.display_name}
                    target={{ url: channelUrl(slot.channel.login), mark: LinkMark.END }}
                    size={LinkSize.MD}
                  />
                  {#if slot.channel.viewers !== undefined}<ViewerCount
                      count={slot.channel.viewers}
                    />{/if}
                </span>
                {#if slot.channel.category}<span class="flex min-w-0 items-center">
                    <CategoryName
                      name={slot.channel.category.name}
                      url={categoryPageUrl(slot.channel.category.name, slot.channel.category.slug)}
                      art={categoryArt(
                        slot.channel.category.name,
                        slot.channel.category.box_art_url,
                      )}
                      size={ThumbSize.XS}
                    />
                  </span>{/if}
              </span>
            </span>
          </div>
        </LinkPair>
        {#if slot.points}
          <div class="col-start-2 @sm:col-start-auto">
            <PointsBalance
              login={slot.channel.login}
              balance={slot.points.balance}
              earned={slot.points.earned_session}
              align={BalanceAlign.WRAP}
            />
          </div>
        {/if}
        <div class="col-span-full min-w-0"><SlotWatched {slot} /></div>
      </div>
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
