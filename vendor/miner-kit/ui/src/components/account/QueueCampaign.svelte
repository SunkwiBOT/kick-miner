<script lang="ts">
  import { cn } from "$lib/utils";
  import { CampaignState, LinkFacet } from "../../lib/accounts/campaign-groups.constants";
  import { type AccountCampaignType, linkFacet } from "../../lib/accounts/campaign-groups.utils";
  import {
    campaignStateView,
    notPinnedView,
    queueReasonView,
    queueStateView,
  } from "../../lib/accounts/campaign-states.utils";
  import { queuedView } from "../../lib/accounts/drops.utils";
  import { campaignDates, queueWhy } from "../../lib/accounts/why.utils";
  import { UNKNOWN_CAMPAIGN_VIEW } from "../../lib/badge-views.constants";
  import { badgeProps } from "../../lib/badge-views.utils";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { CampaignType } from "../../lib/bindings/CampaignType";
  import type { QueueItemType } from "../../lib/bindings/QueueItemType";
  import { QueueReason } from "../../lib/bindings/QueueReason";
  import { campaignArtShape } from "../../lib/catalogue/campaign-picture.utils";
  import {
    campaignArtUrl,
    campaignEnd,
    campaignHeading,
    campaignSubtitle,
  } from "../../lib/catalogue/campaign.utils";
  import { campaignOf } from "../../lib/catalogue/catalogue.svelte";
  import { BoxArtSize } from "../../lib/format.constants";
  import { boxArt, liveCount } from "../../lib/format.utils";
  import { shownName, t } from "../../lib/i18n/i18n.svelte";
  import { ticker } from "../../lib/state/ticker.svelte";
  import { linkMarker, nameText } from "../../lib/text.utils";
  import { farmedForView } from "../../platform/campaign-views";
  import LinkBadge from "../catalogue/LinkBadge.svelte";
  import Badge from "../ui/Badge.svelte";
  import DetailLine from "../ui/DetailLine.svelte";
  import LinkText from "../ui/LinkText.svelte";
  import Thumb from "../ui/Thumb.svelte";
  import { LinkMark, LinkSize } from "../ui/link.constants";
  import { ThumbSize } from "../ui/picture.constants";
  import { RAISED_CLASSES, STRETCHED_BUTTON_CLASSES } from "../ui/ui.constants";
  import CampaignRewardProgress from "./CampaignRewardProgress.svelte";
  import WhyBadge from "./WhyBadge.svelte";
  import { CampaignRewards } from "./campaign-rewards.constants";
  import LeftOutWhy from "./drops/LeftOutWhy.svelte";

  // ! A campaign of the queue, in every list that shows it: its picture, its name with its badges
  // and « Why? », its dates and its rewards. `queued`: null for one kept out, `left` then telling
  // why; `skipped`: one the queue leaves out of its order, dimmed.
  type QueueCampaignPropsType = {
    account: AccountSnapshotType;
    id: string;
    queued: QueueItemType | null;
    left?: AccountCampaignType;
    skipped?: boolean;
    onopen: (campaign: CampaignType) => void;
  };

  let {
    account,
    id,
    queued: item,
    left,
    skipped = false,
    onopen,
  }: QueueCampaignPropsType = $props();

  const REMAINING_DIGITS = 4;

  const c = $derived(left?.campaign ?? campaignOf(account, id));
  const queued = $derived(item && queuedView(item));
  const farmed = $derived(item && farmedForView(item));
  const state = $derived.by(() => {
    if (item) {
      return queueStateView(account, item, ticker.now);
    }

    if (!skipped || !left) {
      return notPinnedView(left?.row);
    }

    const { text, meaning, icon } = campaignStateView(left, ticker.now);

    return { text, meaning, icon };
  });
  const why = $derived(item && queueWhy(item, queueStateView(account, item, ticker.now)));
  const link = $derived(c ? linkFacet(c, item?.linked ?? c.linked) : LinkFacet.NO_LINK);
  // ! A campaign skipped for want of a link says so with its reason.
  const linkShown = $derived(
    link !== LinkFacet.LINKED && !(skipped && left?.state === CampaignState.NOT_LINKED),
  );
  const endsAt = $derived(item?.ends_at ?? c?.ends_at);
  const subtitle = $derived(c ? campaignSubtitle(c) : "");
</script>

<span class={cn("shrink-0", skipped && "opacity-55 grayscale")}>
  <Thumb
    src={boxArt(c ? campaignArtUrl(c) : queued?.art, BoxArtSize.ROW)}
    {...campaignArtShape(c, ThumbSize.XL)}
    fallback={{ name: c ? campaignHeading(c) : (queued?.heading ?? "") }}
  />
</span>
<span class="flex min-w-0 flex-1 flex-col gap-0.5" data-skipped-campaign={skipped ? id : undefined}>
  <span class="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1">
    {#if c}
      <button
        class={cn(
          STRETCHED_BUTTON_CLASSES,
          "group/link block min-w-0 truncate",
          skipped && "opacity-75",
        )}
        type="button"
        onclick={() => onopen(c)}
      >
        <LinkText text={campaignHeading(c)} mark={LinkMark.NONE} size={LinkSize.MD} fit={true} />
      </button>
    {:else if queued?.heading}
      <span class="truncate font-semibold" translate="no">{shownName(queued.heading)}</span>
    {/if}
    <span class={cn(RAISED_CLASSES, "inline-flex max-w-full flex-wrap items-center gap-1.5")}>
      {#if !c && !item?.name}<Badge {...badgeProps(UNKNOWN_CAMPAIGN_VIEW)} />{/if}
      <Badge {...state ?? queueReasonView(item?.reason ?? QueueReason.ORDERED)} />
      {#if why}
        <WhyBadge reasons={why.reasons} delays={why.delays} />
      {:else if left}
        <LeftOutWhy
          {account}
          entry={left}
          chosen={skipped ? undefined : queueReasonView(QueueReason.ORDERED)}
        />
      {/if}
      {#if farmed}<Badge {...farmed} />{/if}
      {#if c && linkShown}<LinkBadge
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
    <span class={cn("mt-1 block", skipped && "opacity-75 grayscale")}>
      <CampaignRewardProgress {account} campaign={c} rewards={CampaignRewards.FOLDS} />
    </span>
  {/if}
</span>
