<script lang="ts">
  import { ensureChannels } from "../../../lib/channels/channels.svelte";
  import { number } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { strong } from "../../../lib/text.utils";
  import RichText from "../../ui/RichText.svelte";
  import {
    axisLabelStep,
    niceTicks,
    xTickAnchor,
    Y_AXIS_LABEL_GAP_PX,
    yAxisLeftPad,
  } from "./chart-scale.utils";
  import ChartChannelList from "./ChartChannelList.svelte";
  import ChartTooltip from "./ChartTooltip.svelte";
  import { reasonLabel } from "../../../lib/events/event-reasons.utils";
  import { reasonTone } from "../stats.utils";
  import type { StatsDayBucketType } from "../stats.types";

  type DailyPointsChartPropsType = {
    days: StatsDayBucketType[];
    reasons: string[];
    ariaLabel: string;
  };

  let { days, reasons, ariaLabel }: DailyPointsChartPropsType = $props();

  const uid = $props.id();
  const tooltipId = `${uid}-tip`;

  // ! Drawn at the container's own measured width (no viewBox up/downscale)
  // so the axis text stays `text-tiny` size at every width; 760 is only
  // the pre-mount guess, replaced once `bind:clientWidth` reports the real one.
  let measuredWidth = $state(0);
  const WIDTH = $derived(measuredWidth > 0 ? Math.round(measuredWidth) : 760);
  const HEIGHT = 200;
  const PAD_RIGHT = 8;
  const PAD_BOTTOM = 18;
  const PAD_TOP = 8;

  const maxRaw = $derived(Math.max(1, ...days.map((day) => day.total)));
  const gridValues = $derived(niceTicks(maxRaw));
  const maxTotal = $derived(Math.max(...gridValues, 1));

  const PAD_LEFT = $derived(yAxisLeftPad(gridValues.map(number)));
  const plotWidth = $derived(WIDTH - PAD_LEFT - PAD_RIGHT);
  const plotHeight = $derived(HEIGHT - PAD_TOP - PAD_BOTTOM);

  const barGap = $derived(plotWidth / Math.max(1, days.length));
  const barWidth = $derived(Math.max(2, barGap * 0.64));

  const longestDayLabel = $derived(Math.max(0, ...days.map((day) => day.dateLabel.length)));
  const tickEvery = $derived(axisLabelStep(longestDayLabel, barGap));
  const lastTickIndex = $derived(
    Math.floor((days.length - 1) / Math.max(1, tickEvery)) * tickEvery,
  );

  const yOf = (value: number): number => PAD_TOP + plotHeight - (value / maxTotal) * plotHeight;
  const barX = (index: number): number => PAD_LEFT + index * barGap + (barGap - barWidth) / 2;

  const segmentsOf = (day: StatsDayBucketType) => {
    let cursor = 0;

    return reasons
      .map((reason) => {
        const value = day.byReason[reason] ?? 0;
        const y = yOf(cursor + value);
        const height = yOf(cursor) - y;

        cursor += value;

        return { reason, value, y, height };
      })
      .filter((segment) => segment.value > 0);
  };

  const daySegments = $derived(days.map(segmentsOf));

  // ! One day's reason, picked by the pointer or the arrow keys: what the tooltip describes.
  let active = $state<{ day: number; reason: string } | null>(null);

  const activeDay = $derived(active ? days[active.day] : undefined);
  const activeSegment = $derived(
    active
      ? daySegments[active.day]?.find((segment) => segment.reason === active?.reason)
      : undefined,
  );
  const activeChannels = $derived(
    activeDay && active ? activeDay.channels[active.reason] : undefined,
  );

  $effect(() => {
    if (activeChannels) {
      ensureChannels(activeChannels.top.map((row) => row.login));
    }
  });

  // ! The segment under the pointer's height, or the day's top one above the bar: a thin
  // segment stays reachable without aiming at its single pixel.
  const pick = (dayIndex: number, pointerY: number): void => {
    const segments = daySegments[dayIndex] ?? [];

    if (segments.length === 0) {
      active = null;

      return;
    }

    const hit =
      segments.find((segment) => pointerY >= segment.y && pointerY <= segment.y + segment.height) ??
      (pointerY < (segments.at(-1)?.y ?? 0) ? segments.at(-1) : segments[0]);

    active = hit ? { day: dayIndex, reason: hit.reason } : null;
  };

  const pointerAt = (event: PointerEvent): void => {
    const box = (event.currentTarget as SVGElement).getBoundingClientRect();
    const x = event.clientX - box.left;
    const index = Math.floor((x - PAD_LEFT) / barGap);

    if (index < 0 || index >= days.length) {
      active = null;

      return;
    }

    pick(index, event.clientY - box.top);
  };

  const topOf = (day: number): { day: number; reason: string } | null => {
    const top = daySegments[day]?.at(-1);

    return top ? { day, reason: top.reason } : null;
  };

  const stepDay = (from: number, step: number): number => {
    for (let index = from + step; index >= 0 && index < days.length; index += step) {
      if (daySegments[index].length > 0) {
        return index;
      }
    }

    return from;
  };

  const stepSegment = (
    current: { day: number; reason: string },
    step: number,
  ): { day: number; reason: string } => {
    const segments = daySegments[current.day];
    const at = segments.findIndex((segment) => segment.reason === current.reason) + step;
    const next = segments[Math.max(0, Math.min(segments.length - 1, at))];

    return { day: current.day, reason: next.reason };
  };

  // ! The first arrow press lands on the latest day with points; the next ones move by day
  // (left, right) or by reason within it (up, down).
  const onkeydown = (event: KeyboardEvent): void => {
    const moves: Record<string, (current: { day: number; reason: string }) => typeof active> = {
      ArrowLeft: (current) => topOf(stepDay(current.day, -1)),
      ArrowRight: (current) => topOf(stepDay(current.day, 1)),
      ArrowUp: (current) => stepSegment(current, 1),
      ArrowDown: (current) => stepSegment(current, -1),
      Escape: () => null,
    };
    const move = moves[event.key];

    if (!move) {
      return;
    }

    event.preventDefault();
    active = active
      ? move(active)
      : event.key === "Escape"
        ? null
        : topOf(daySegments.findLastIndex((segments) => segments.length > 0));
  };

  const tipX = $derived(active ? barX(active.day) + barWidth / 2 : 0);
  const tipY = $derived(activeSegment ? activeSegment.y : 0);
  const listedPoints = $derived(activeChannels?.top.reduce((sum, row) => sum + row.points, 0) ?? 0);

  // ! Drawn at 1:1 scale (`WIDTH`/`HEIGHT` match the SVG's own CSS size), so the chart's own box
  // plus the local x/y gives the tip's point in the viewport, read fresh on every call.
  let svg = $state<SVGSVGElement>();

  const anchor = $derived.by(() => {
    const node = svg;
    const x = tipX;
    const y = tipY;

    return {
      getBoundingClientRect: (): DOMRect => {
        const box = node?.getBoundingClientRect();

        return new DOMRect((box?.left ?? 0) + x, (box?.top ?? 0) + y, 0, 0);
      },
    };
  });
</script>

<figure class="flex flex-col gap-2" bind:clientWidth={measuredWidth}>
  <!-- ! Focusable so the arrow keys walk the days and their reasons; the tip says which one. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
  <div
    class="relative rounded-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
    role="group"
    tabindex="0"
    aria-label={ariaLabel}
    aria-describedby={activeSegment ? tooltipId : undefined}
    {onkeydown}
    onblur={() => (active = null)}
  >
    <svg
      bind:this={svg}
      width={WIDTH}
      height={HEIGHT}
      viewBox={`0 0 ${WIDTH} ${HEIGHT}`}
      aria-hidden="true"
      class="block touch-pan-y text-muted-foreground"
      onpointermove={pointerAt}
      onpointerdown={pointerAt}
      onpointerleave={() => (active = null)}
    >
      {#each gridValues as grid (grid)}
        <line
          x1={PAD_LEFT}
          x2={WIDTH - PAD_RIGHT}
          y1={yOf(grid)}
          y2={yOf(grid)}
          class="stroke-border"
          stroke-width="1"
        />
        <text
          x={PAD_LEFT - Y_AXIS_LABEL_GAP_PX}
          y={yOf(grid) + 3}
          text-anchor="end"
          class="fill-current text-tiny"
        >
          {number(grid)}
        </text>
      {/each}
      {#if active}
        <rect
          x={PAD_LEFT + active.day * barGap}
          y={PAD_TOP}
          width={barGap}
          height={plotHeight}
          class="fill-foreground/5"
        />
      {/if}
      {#each days as day, index (day.ms)}
        {@const x = barX(index)}
        {#each daySegments[index] as segment (segment.reason)}
          {@const lit = active?.day === index && active.reason === segment.reason}
          <rect
            {x}
            y={segment.y}
            width={barWidth}
            height={Math.max(segment.height, 1)}
            class={[
              reasonTone(segment.reason).fill,
              "transition-opacity",
              active && !lit && "opacity-60",
              lit && "stroke-foreground",
            ]}
            stroke-width={lit ? 1.5 : 0}
            rx="1"
          />
        {/each}
        {#if index % tickEvery === 0}
          <text
            x={x + barWidth / 2}
            y={HEIGHT - 4}
            text-anchor={xTickAnchor(index === 0, index === lastTickIndex)}
            class="fill-current text-tiny"
          >
            {day.dateLabel}
          </text>
        {/if}
      {/each}
    </svg>
    {#if active && activeDay && activeSegment}
      <ChartTooltip id={tooltipId} {anchor}>
        <p class="flex items-center justify-between gap-4 text-muted-foreground">
          <span>{activeDay.dateLabel}</span>
          <RichText text={t.stats_tooltip_day_total({ points: strong(number(activeDay.total)) })} />
        </p>
        <p class="flex items-center justify-between gap-4 font-medium">
          <span class="flex items-center gap-1.5">
            <span
              class={`size-2.5 shrink-0 rounded-sm ${reasonTone(activeSegment.reason).bg}`}
              aria-hidden="true"
            ></span>
            {reasonLabel(activeSegment.reason)}
          </span>
          <span class="font-semibold tabular-nums">{number(activeSegment.value)}</span>
        </p>
        {#if activeChannels}
          <ChartChannelList
            rows={activeChannels.top}
            othersCount={activeChannels.count - activeChannels.top.length}
            othersPoints={activeSegment.value - listedPoints}
          />
        {/if}
      </ChartTooltip>
    {/if}
  </div>
  <figcaption class="flex flex-wrap items-center gap-x-3 gap-y-1.5 text-tiny text-muted-foreground">
    {#each reasons as reason (reason)}
      <span class="flex items-center gap-1.5">
        <span class={`size-2.5 shrink-0 rounded-sm ${reasonTone(reason).bg}`} aria-hidden="true"
        ></span>
        {reasonLabel(reason)}
      </span>
    {/each}
  </figcaption>
</figure>
