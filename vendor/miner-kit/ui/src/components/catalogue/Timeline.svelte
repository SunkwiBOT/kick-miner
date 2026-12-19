<script lang="ts" generics="T">
  import {
    getTimelineRange,
    getTimelineTicks,
    getTodayBand,
    nextZoneMidnight,
    toRangePercent,
    type TimelineRowType,
  } from "../../lib/catalogue/timeline.utils";
  import { timePreferences } from "../../lib/time/time.svelte";
  import VirtualList from "../ui/VirtualList.svelte";
  import type { ListSize } from "../ui/virtual-list.constants";
  import TimelineAxis from "./TimelineAxis.svelte";
  import TimelineRow from "./TimelineRow.svelte";
  import {
    DEFAULT_LANE_WIDTH,
    TIMELINE_ROW_ESTIMATE_PX,
    TimelineZoom,
  } from "../../lib/catalogue/timeline.constants";

  type TimelinePropsType = {
    rows: TimelineRowType<T>[];
    now: number;
    zoom: TimelineZoom;
    size: ListSize;
    onopen: (value: T) => void;
    onopengroup: (values: T[]) => void;
  };

  let { rows, now, zoom, size, onopen, onopengroup }: TimelinePropsType = $props();

  let laneWidth = $state(DEFAULT_LANE_WIDTH);

  const zone = $derived(timePreferences.zone);
  const range = $derived(getTimelineRange(zoom, now, zone));
  const ticks = $derived(getTimelineTicks(range, zone));
  const today = $derived(getTodayBand(range, now, zone));
  const todayEnd = $derived(nextZoneMidnight(now, zone));
  const nowPercent = $derived(toRangePercent(range, now));
</script>

<div class="flex min-w-0 flex-col gap-3">
  <div class="timeline rounded-xl bg-card ring-1 ring-foreground/10">
    <TimelineAxis {ticks} {range} {zoom} {now} {nowPercent} bind:laneWidth />

    <div class="body rounded-b-xl">
      <div class="guides" aria-hidden="true">
        {#each ticks as tick (tick.time)}
          <div class="line" class:midnight={tick.isMidnight} style:left="{tick.percent}%"></div>
        {/each}
        <div class="today" style:left="{today.left}%" style:width="{today.width}%"></div>
        <div class="now-line" style:left="{nowPercent}%"></div>
      </div>
      <VirtualList
        items={rows}
        key={(row) => row.key}
        estimate={TIMELINE_ROW_ESTIMATE_PX}
        {size}
        tag="ul"
        class="m-0 list-none"
      >
        {#snippet item(row)}
          <TimelineRow {row} {range} {laneWidth} {now} {todayEnd} {onopen} {onopengroup} />
        {/snippet}
      </VirtualList>
    </div>
  </div>
</div>

<style>
  .timeline {
    --head-width: 248px;
    /* ! PageBody's scroller padding (p-6, p-3 on a phone): the axis is pulled up as much to stick to the very top. */
    --scroller-padding: 24px;
    position: relative;
    isolation: isolate;
  }

  .body {
    position: relative;
    overflow: hidden;
  }
  .guides {
    position: absolute;
    top: 0;
    bottom: 0;
    left: var(--head-width);
    right: 0;
    z-index: 1;
    overflow: hidden;
    pointer-events: none;
  }
  .line {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 1px;
    background: var(--muted);
  }
  .line.midnight {
    background: var(--border);
  }
  .today {
    position: absolute;
    top: 0;
    bottom: 0;
    background: var(--foreground);
    opacity: 0.03;
  }
  .now-line {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 2px;
    margin-left: -1px;
    background: var(--primary);
  }
  @media (max-width: 860px) {
    .timeline {
      --head-width: 150px;
    }
  }

  /* ! Follows PageBody's max-md:p-3: the two change together. */
  @media (width < 48rem) {
    .timeline {
      --head-width: 116px;
      --scroller-padding: 12px;
    }
  }
</style>
