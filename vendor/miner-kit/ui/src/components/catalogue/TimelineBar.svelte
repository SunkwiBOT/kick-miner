<script lang="ts" generics="T">
  import { PictureExemption } from "../ui/picture.constants";
  import {
    getBarGeometry,
    getLabelPlacement,
    getNextBarIndex,
  } from "../../lib/catalogue/timeline.utils";
  import type { TimelineItemType, TimelineRangeType } from "../../lib/catalogue/timeline.utils";
  import { shortDuration } from "../../lib/format.utils";
  import { shownName, t } from "../../lib/i18n/i18n.svelte";
  import { nameText, strong } from "../../lib/text.utils";
  import { formatClock, formatDayMonth, formatWeekdayDayMonth } from "../../lib/time/time.utils";
  import {
    BAR_PADDING_PX,
    BarLabelPlacement,
    TIMELINE_PILL_MS,
  } from "../../lib/catalogue/timeline.constants";
  import Badge from "../ui/Badge.svelte";
  import RichText from "../ui/RichText.svelte";
  import Tip from "../ui/Tip.svelte";
  import { STRETCHED_BUTTON_CLASSES } from "../ui/ui.constants";
  import TimeLeftBadge from "./TimeLeftBadge.svelte";

  type TimelineBarPropsType = {
    item: TimelineItemType<T>;
    rowName: string;
    range: TimelineRangeType;
    height: number;
    stacked: boolean;
    laneWidth: number;
    now: number;
    todayEnd: number;
    onopen: (value: T) => void;
  };

  let {
    item,
    rowName,
    range,
    height,
    stacked,
    laneWidth,
    now,
    todayEnd,
    onopen,
  }: TimelineBarPropsType = $props();

  let brokenImage = $state<string | null>(null);

  const image = $derived(item.image && item.image !== brokenImage ? item.image : null);

  const geometry = $derived(getBarGeometry(range, item.start, item.end, now));

  const endLabel = $derived.by(() => {
    if (geometry?.isCutRight) {
      return t.timeline_until({ date: strong(formatDayMonth(item.end)) });
    }

    return item.end < todayEnd
      ? t.timeline_ends_today({ endTime: strong(formatClock(item.end)) })
      : t.timeline_ends_on({
          date: strong(formatWeekdayDayMonth(item.end)),
          endTime: strong(formatClock(item.end)),
        });
  });

  const left = $derived(item.end - now);

  const pill = $derived(
    left > 0 && left < TIMELINE_PILL_MS
      ? t.timeline_left({ remainingTime: strong(shortDuration(left)) })
      : "",
  );

  let measured = $state(0);

  // ! Measured, never guessed: a label wider than its bar is drawn outside, so no bar cuts its own label.
  const labelWidth = $derived(measured + 2 * BAR_PADDING_PX);

  const placement = $derived(
    geometry ? getLabelPlacement(geometry, laneWidth, labelWidth) : BarLabelPlacement.INSIDE,
  );

  const onkeydown = (event: KeyboardEvent): void => {
    const track =
      event.currentTarget instanceof HTMLElement
        ? event.currentTarget.closest("[data-track]")
        : null;

    if (!track) {
      return;
    }

    const buttons = Array.from(track.querySelectorAll<HTMLButtonElement>("[data-bar-button]"));
    const next = getNextBarIndex(
      buttons.findIndex((button) => button === event.currentTarget),
      event.key,
      buttons.length,
    );
    const target = next === null ? undefined : buttons.at(next);

    if (target) {
      event.preventDefault();
      target.focus();
    }
  };
</script>

{#snippet label()}
  <span class="sr-only">{`${shownName(rowName)}: `}</span>
  {#if image}<img
      data-picture-exempt={PictureExemption.BARE}
      class="size-4.5 shrink-0 object-contain"
      src={image}
      alt=""
      loading="lazy"
      decoding="async"
      onerror={() => (brokenImage = image)}
    />{/if}
  <span class="name min-w-0 truncate">{shownName(item.name)}</span>
  <span class="shrink-0 font-normal text-muted-foreground"><RichText text={endLabel} /></span>
  {#if pill}<TimeLeftBadge text={pill} urgent={true} />{/if}
  {#if item.tag}<Badge
      text={item.tag.text}
      meaning={item.tag.meaning}
      icon={item.tag.icon}
      hint={item.tag.hint}
    />{/if}
{/snippet}

{#if geometry}
  <div
    class={["item", stacked && "band transition-colors hover:bg-accent"]}
    style:--bar-pad="{BAR_PADDING_PX}px"
  >
    <span
      class="measure text-hint font-semibold"
      aria-hidden="true"
      inert
      bind:offsetWidth={measured}
    >
      {@render label()}
    </span>
    <Tip text={`${nameText(rowName)}: ${nameText(item.name)}`} whenCut={true}>
      {#snippet children(props)}
        <button
          {...props}
          class="hit block w-full cursor-pointer after:z-2 {STRETCHED_BUTTON_CLASSES}"
          data-bar-button
          type="button"
          style:height="{height}px"
          onclick={() => onopen(item.value)}
          {onkeydown}
        >
          <span
            class="bar text-hint font-semibold text-foreground"
            class:cut-left={geometry.isCutLeft}
            class:cut-right={geometry.isCutRight}
            class:outside={placement !== BarLabelPlacement.INSIDE}
            class:muted={item.tag?.muted}
            data-bar
            style:margin-left="{geometry.left}%"
            style:width="{geometry.width}%"
            style:--p="{geometry.progress}%"
          >
            {#if placement === BarLabelPlacement.INSIDE}
              {@render label()}
            {:else if placement === BarLabelPlacement.BELOW}
              <span class="sr-only">{@render label()}</span>
            {:else}
              <span class="beside" class:left={placement === BarLabelPlacement.LEFT}>
                {@render label()}
              </span>
            {/if}
          </span>
        </button>
      {/snippet}
    </Tip>
    {#if placement === BarLabelPlacement.BELOW}
      <!-- ! A copy for the eye: the bar carries the label for the keyboard and screen readers. -->
      <div
        class="below text-hint font-semibold text-foreground"
        inert
        style:padding-left="min({geometry.left}%, max(0px, calc(100% - {Math.min(
          labelWidth,
          laneWidth / 2,
        )}px)))"
      >
        {@render label()}
      </div>
    {/if}
  </div>
{/if}

<style>
  /* ! The bands share the lane's whole height, so a stacked row has no gap between two targets. */
  .item {
    display: flex;
    flex: 1 0 auto;
    flex-direction: column;
    justify-content: center;
    padding: calc(var(--lane-gap) / 2) 0;
  }
  .item:first-child {
    padding-top: var(--lane-pad);
  }
  .item:last-child {
    padding-bottom: var(--lane-pad);
  }
  .item.band {
    position: relative;
  }
  .measure {
    position: absolute;
    top: 0;
    left: 0;
    display: flex;
    align-items: center;
    gap: 6px;
    line-height: 1.2;
    white-space: nowrap;
    visibility: hidden;
    pointer-events: none;
  }
  .bar {
    position: relative;
    z-index: 3;
    display: flex;
    align-items: center;
    gap: 6px;
    height: 100%;
    min-width: 6px;
    padding: 0 var(--bar-pad);
    border-radius: var(--radius);
    background: linear-gradient(to right, var(--muted) 0 var(--p), var(--input) var(--p));
    line-height: 1.2;
    white-space: nowrap;
  }
  /* ! Hatched, not plain grey: a plain grey bar reads as one watched to the end. */
  .bar.muted {
    background: repeating-linear-gradient(
      135deg,
      var(--muted) 0 6px,
      color-mix(in oklab, var(--muted), var(--muted-foreground) 18%) 6px 12px
    );
    color: var(--muted-foreground);
  }
  .bar::after {
    content: "";
    position: absolute;
    inset: 0;
    z-index: -1;
    border-radius: inherit;
    background: var(--foreground);
    opacity: 0;
    transition: opacity 0.12s ease;
    pointer-events: none;
  }
  .hit:hover .bar::after {
    opacity: 0.1;
  }
  .bar.cut-left {
    border-top-left-radius: 0;
    border-bottom-left-radius: 0;
  }
  .bar.cut-right {
    border-top-right-radius: 0;
    border-bottom-right-radius: 0;
  }
  .bar:not(.outside) {
    overflow: hidden;
  }
  .bar.outside {
    padding: 0;
  }
  .beside {
    position: absolute;
    top: 50%;
    left: calc(100% + var(--bar-pad));
    display: flex;
    align-items: center;
    gap: 6px;
    transform: translateY(-50%);
  }
  .beside.left {
    left: auto;
    right: calc(100% + var(--bar-pad));
  }
  /* ! Clicks fall through to the button's stretched target. */
  .below {
    position: relative;
    z-index: 3;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 6px;
    padding-top: 4px;
    line-height: 1.2;
    pointer-events: none;
  }
  .below .name {
    max-width: 100%;
  }
</style>
