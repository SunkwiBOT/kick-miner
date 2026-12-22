<script lang="ts">
  import { Popover, PopoverContent, PopoverTrigger } from "$lib/components/ui/popover";
  import { accountEarning } from "../../lib/accounts/account-state.utils";
  import { type LinkNoticeType, linkNoticeView } from "../../lib/accounts/campaign-states.utils";
  import { REWARD_KINDS } from "../../lib/accounts/reward-priority.utils";
  import {
    type BadgeViewType,
    MINING_VIEW,
    REWARD_DONE_VIEW,
    REWARD_WAITING_VIEW,
  } from "../../lib/badge-views.constants";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { CampaignType } from "../../lib/bindings/CampaignType";
  import type { TimedDropType } from "../../lib/bindings/TimedDropType";
  import { minesDrop } from "../../lib/catalogue/campaign-progress.utils";
  import { dropTotals } from "../../lib/catalogue/campaign.utils";
  import { number, percent } from "../../lib/format.utils";
  import { shownName, t } from "../../lib/i18n/i18n.svelte";
  import { ticker } from "../../lib/state/ticker.svelte";
  import { strong } from "../../lib/text.utils";
  import LinkGameButton from "../catalogue/LinkGameButton.svelte";
  import Badge from "../ui/Badge.svelte";
  import ProgressLine from "../ui/ProgressLine.svelte";
  import RichText from "../ui/RichText.svelte";
  import Thumb from "../ui/Thumb.svelte";
  import { BadgeLook } from "../ui/badge.constants";
  import { HoverPopover } from "../ui/hover-popover.svelte";
  import { PictureKind, ThumbSize } from "../ui/picture.constants";
  import { campaignFill } from "../ui/progress-fill.utils";
  import { dropLook, ProgressLayout } from "../ui/ui.constants";
  import WhyLine from "./WhyLine.svelte";
  import { SegmentStage } from "./campaign-rewards.constants";

  // ! One reward's stretch of its campaign's bar, as long as its minutes, its own track filled to
  // its own progress: its bubble tells the reward (picture, name, type, state), its minutes and
  // its step, what comes before it, and the `problem` a notice has with it as its « Why? » with
  // the action. `moving`: the bar's tip rides its fill. `tabbable`: the one stretch Tab reaches.
  type RewardSegmentPropsType = {
    account: AccountSnapshotType;
    campaign: CampaignType;
    drop: TimedDropType;
    step: number;
    steps: number;
    previous: TimedDropType | undefined;
    stage: SegmentStage;
    moving: boolean;
    problem: LinkNoticeType | null;
    tabbable: boolean;
    // ! The arrows, Home and End on the stretch: the bar moves the focus.
    onmove: (event: KeyboardEvent) => void;
  };

  let {
    account,
    campaign,
    drop,
    step,
    steps,
    previous,
    stage,
    moving,
    problem,
    tabbable,
    onmove,
  }: RewardSegmentPropsType = $props();

  const bubble = new HoverPopover();

  const totals = $derived(dropTotals(drop));
  const kind = $derived(drop.benefits.at(0)?.kind);
  const kindView = $derived(kind ? REWARD_KINDS[kind] : null);
  const farmed = $derived(accountEarning(account, ticker.now) && minesDrop(account, drop.id));

  const view: BadgeViewType = $derived.by(() => {
    if (stage === SegmentStage.DONE) {
      return REWARD_DONE_VIEW;
    }

    return farmed ? MINING_VIEW : REWARD_WAITING_VIEW;
  });

  const stepText = $derived(
    t.campaign_step_short({ current: strong(number(step)), total: strong(number(steps)) }),
  );
</script>

<Popover bind:open={() => bubble.open, bubble.change}>
  <PopoverTrigger>
    {#snippet child({ props })}
      <button
        {...props}
        type="button"
        class="group/segment relative grid h-6.5 min-w-[min(--spacing(7),calc((100%-(var(--segments)-1)*var(--segment-gap))/var(--segments)))] basis-0 cursor-pointer items-center rounded-md outline-none focus-visible:ring-2 focus-visible:ring-ring"
        style:flex-grow={Math.max(totals.required, 1)}
        style:--segments={steps}
        tabindex={tabbable ? 0 : -1}
        aria-label={`${shownName(drop.name)} · ${view.text()}`}
        onclickcapture={bubble.press}
        onkeydown={onmove}
        onpointerenter={(event) => bubble.hover(event, true)}
        onpointerleave={(event) => bubble.hover(event, false)}
        data-reward-segment={drop.id}
        data-stage={stage}
        data-problem={problem ? "" : undefined}
      >
        <span class="segment-track" aria-hidden="true" data-segment-track>
          <span class="segment-fill" style:width="{percent(totals.current, totals.required)}%"
          ></span>
        </span>
        {#if moving}<span
            class="segment-tip"
            style:--segment-progress="{percent(totals.current, totals.required)}%"
            aria-hidden="true"
          ></span>{/if}
      </button>
    {/snippet}
  </PopoverTrigger>
  <PopoverContent
    class="flex w-[19rem] flex-col gap-2.5 p-3"
    data-segment-reward={drop.id}
    align="center"
    onpointerenter={(event) => bubble.hover(event, true)}
    onpointerleave={(event) => bubble.hover(event, false)}
  >
    <span class="flex min-w-0 items-center gap-2.5">
      <Thumb
        src={drop.benefits.at(0)?.image_url}
        kind={PictureKind.TILE}
        size={ThumbSize.MD}
        fallback={{ name: drop.benefits.at(0)?.name ?? drop.name }}
      />
      <span class="flex min-w-0 flex-col gap-1.5">
        <span class="text-sm font-semibold [overflow-wrap:anywhere]" translate="no">
          {shownName(drop.name)}
        </span>
        <span class="flex flex-wrap items-center gap-1.5">
          {#if kindView?.named}<Badge
              text={kindView.label()}
              meaning={BadgeLook.REWARD_KIND}
              hint={kindView.hint()}
            />{/if}
          <Badge text={view.text()} meaning={view.meaning} icon={view.icon} hint={view.hint?.()} />
        </span>
      </span>
    </span>
    <span class="flex min-w-0 items-center gap-2.5 text-xs">
      <span class="min-w-0 flex-1">
        <ProgressLine
          current={Math.min(totals.current, totals.required)}
          required={totals.required}
          layout={ProgressLayout.BESIDE}
          look={dropLook(farmed)}
          fill={campaignFill(campaign)}
        />
      </span>
      <span class="shrink-0 text-muted-foreground"><RichText text={stepText} /></span>
    </span>
    {#if stage === SegmentStage.NEXT && previous}<span class="text-xs text-muted-foreground">
        <RichText text={t.reward_segment_after({ reward: strong(shownName(previous.name)) })} />
      </span>{/if}
    {#if problem}
      <ul class="m-0 flex list-none flex-col gap-2 p-0">
        <WhyLine view={linkNoticeView(problem)} />
      </ul>
      <div class="flex flex-wrap gap-2"><LinkGameButton {account} {campaign} /></div>
    {/if}
  </PopoverContent>
</Popover>

<style>
  /* ! Each stretch's own track, as tall as a Drop's bar; pointed at, pressed or reached from the
     keyboard, it grows and lights up while the others fade. */
  .segment-track {
    position: relative;
    display: block;
    height: 10px;
    overflow: hidden;
    border: 1px solid var(--border-strong);
    border-radius: 3px;
    background: var(--muted);
    transition:
      height 140ms ease-out,
      opacity 140ms ease-out,
      border-color 140ms ease-out,
      box-shadow 140ms ease-out;
  }

  /* ! The bar's own ends take the one 4 px corner, never a pill. */
  button:first-child .segment-track {
    border-start-start-radius: 4px;
    border-end-start-radius: 4px;
  }

  button:last-child .segment-track {
    border-start-end-radius: 4px;
    border-end-end-radius: 4px;
  }

  .segment-fill {
    position: absolute;
    inset-block: 0;
    inset-inline-start: 0;
    background: var(--segment-color);
  }

  [data-stage="NOW"] .segment-fill,
  [data-stage="NEXT"] .segment-fill {
    background: repeating-linear-gradient(
      135deg,
      var(--segment-color) 0 6px,
      color-mix(in oklab, var(--segment-color) 80%, white) 6px 12px
    );
  }

  [data-stage="NEXT"] .segment-fill {
    opacity: 0.4;
  }

  [data-stage="NOW"] .segment-track {
    border-color: color-mix(in oklab, var(--segment-color) 80%, white);
    box-shadow: 0 0 0 2px color-mix(in oklab, var(--segment-color) 30%, transparent);
  }

  [data-problem] .segment-track {
    border-color: var(--warning-emphasis);
  }

  [data-problem] .segment-fill {
    opacity: 1;
    background: repeating-linear-gradient(
      135deg,
      var(--warning-emphasis) 0 6px,
      color-mix(in oklab, var(--warning-emphasis) 70%, black) 6px 12px
    );
  }

  button:hover .segment-track,
  button:focus-visible .segment-track,
  button[aria-expanded="true"] .segment-track {
    height: 16px;
    border-color: var(--foreground);
    box-shadow: 0 0 0 3px color-mix(in oklab, var(--foreground) 18%, transparent);
  }

  :global([data-reward-segments]:has([aria-expanded="true"]))
    button:not([aria-expanded="true"])
    .segment-track {
    opacity: 0.45;
  }

  /* ! The tip ends where the fill ends, flush with the track's start below its own size: never
     past either end of its stretch. */
  .segment-tip {
    --segment-tip: 8px;
    position: absolute;
    top: 50%;
    inset-inline-start: max(var(--segment-tip), var(--segment-progress));
    width: var(--segment-tip);
    height: var(--segment-tip);
    margin-block-start: calc(var(--segment-tip) / -2);
    margin-inline-start: calc(var(--segment-tip) * -1);
    border-radius: 50%;
    background: white;
    box-shadow: 0 0 8px 3px var(--segment-color);
    pointer-events: none;
  }
</style>
