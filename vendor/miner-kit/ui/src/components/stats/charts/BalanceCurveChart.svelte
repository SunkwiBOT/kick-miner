<script lang="ts">
  import type { MinerEventType } from "../../../lib/bindings/MinerEventType";
  import { eventText } from "../../../lib/events/event-text.utils";
  import { number } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { pointsText, strong, type SentenceType } from "../../../lib/text.utils";
  import { DAY_MS, MINUTE_MS } from "../../../lib/time/time.constants";
  import { formatClock, formatDayMonth, formatShortDateTime } from "../../../lib/time/time.utils";
  import { curveMarker } from "../curve-markers";
  import Icon from "../../ui/Icon.svelte";
  import Part from "../../ui/Part.svelte";
  import Parts from "../../ui/Parts.svelte";
  import RichText from "../../ui/RichText.svelte";
  import type { StatsCurveMarkerType, StatsCurveViewType } from "../stats.types";
  import {
    axisLabelCount,
    curveYTicks,
    xTickAnchor,
    Y_AXIS_LABEL_GAP_PX,
    yAxisLeftPad,
  } from "./chart-scale.utils";
  import ChartTooltip from "./ChartTooltip.svelte";
  import {
    balanceAt,
    clampView,
    clusterMarkers,
    curvePoints,
    lastIndexAtOrBefore,
    pointsInView,
    type CurveMarkedEventType,
  } from "./curve.utils";

  type BalanceCurveChartPropsType = {
    events: MinerEventType[];
    domainStart: number;
    domainEnd: number;
    height: number;
    ariaLabel: string;
    // ! Shared by every copy of the chart (the page's and the expanded one): `null` is the whole period.
    view: StatsCurveViewType | null;
    onview: (view: StatsCurveViewType | null) => void;
  };

  let {
    events,
    domainStart,
    domainEnd,
    height,
    ariaLabel,
    view,
    onview,
  }: BalanceCurveChartPropsType = $props();

  const uid = $props.id();
  const tooltipId = `${uid}-tip`;
  const clipId = `${uid}-clip`;

  const PAD_RIGHT = 12;
  const PAD_TOP = 14;
  const PAD_BOTTOM = 22;
  const MARKER_RADIUS = 9;
  const ICON_SIZE = 12;
  const PLAIN_MARKER_RADIUS = 2.5;
  const HOVER_MARKER_RADIUS = 4;
  // ! A drag shorter than this is a click, not a zoom.
  const BRUSH_MIN_PX = 8;
  const VIEW_MIN_SPAN_MS = 15 * MINUTE_MS;
  const TOOLTIP_EVENTS_MAX = 6;
  // ! From this span up, the axis's up-to-6 ticks are over a day apart: dates alone stay distinct.
  const TICK_DAYS_ONLY_SPAN_MS = 6 * DAY_MS;

  // ! Drawn at the container's own measured width (no viewBox up/downscale)
  // so the axis text stays `text-tiny` size at every width; 760 is only
  // the pre-mount guess, replaced once `bind:clientWidth` reports the real one.
  let measuredWidth = $state(0);
  const WIDTH = $derived(measuredWidth > 0 ? Math.round(measuredWidth) : 760);

  const domain = $derived({ start: domainStart, end: domainEnd });
  const shown = $derived(view ?? domain);

  const points = $derived(curvePoints(events));
  const visiblePoints = $derived(pointsInView(points, shown));

  const gridValues = $derived(curveYTicks(visiblePoints.map((p) => p.balance)));
  const gridLabels = $derived(gridValues.map(number));
  const domainMin = $derived(gridValues[0] ?? 0);
  const domainMax = $derived(gridValues[gridValues.length - 1] ?? 1);

  const PAD_LEFT = $derived(yAxisLeftPad(gridLabels));
  const plotWidth = $derived(WIDTH - PAD_LEFT - PAD_RIGHT);
  const plotHeight = $derived(height - PAD_TOP - PAD_BOTTOM);

  const xOf = (ms: number): number =>
    PAD_LEFT + ((ms - shown.start) / (shown.end - shown.start || 1)) * plotWidth;

  const msOf = (x: number): number =>
    shown.start + ((x - PAD_LEFT) / (plotWidth || 1)) * (shown.end - shown.start);

  const yOf = (balance: number): number =>
    PAD_TOP + plotHeight - ((balance - domainMin) / (domainMax - domainMin || 1)) * plotHeight;

  const inView = (ms: number): boolean => ms >= shown.start && ms <= shown.end;

  // ! The balance holds until the next event changes it: a step, not a slope between two reads.
  const linePath = $derived(
    visiblePoints
      .map((p, i) =>
        i === 0 ? `M${xOf(p.ms)},${yOf(p.balance)}` : `H${xOf(p.ms)} V${yOf(p.balance)}`,
      )
      .join(" "),
  );

  const areaPath = $derived(
    visiblePoints.length === 0
      ? ""
      : `${linePath} V${yOf(domainMin)} H${xOf(visiblePoints[0].ms)} Z`,
  );

  const marked = $derived(
    events.flatMap((event): CurveMarkedEventType[] => {
      const marker = curveMarker(event);
      const ms = Date.parse(event.at);

      return marker && inView(ms) ? [{ ms, event, marker }] : [];
    }),
  );

  const clusters = $derived(clusterMarkers(marked, xOf, MARKER_RADIUS * 2));

  type TargetType = {
    x: number;
    y: number;
    from: number;
    to: number;
    balance: number;
    entries: { event: MinerEventType; marker: StatsCurveMarkerType | null }[];
  };

  // ! What the pointer and the arrow keys move between: each group of marked events, and every
  // other event that moved the balance. A group sits where it starts and tells the balance it ends
  // on, after the last of the events it lists.
  const targets = $derived.by((): TargetType[] => {
    const grouped = clusters.map((cluster) => {
      const from = cluster.items[0].ms;
      const to = cluster.items.at(-1)?.ms ?? from;

      return {
        x: cluster.x,
        y: yOf(balanceAt(points, from)),
        from,
        to,
        balance: balanceAt(points, to),
        entries: cluster.items.map(({ event, marker }) => ({ event, marker })),
      };
    });
    const plain = events.flatMap((event): TargetType[] => {
      const ms = Date.parse(event.at);
      const balance = event.context.balance;

      if (balance === undefined || !inView(ms) || curveMarker(event)) {
        return [];
      }

      return [
        {
          x: xOf(ms),
          y: yOf(balance),
          from: ms,
          to: ms,
          balance,
          entries: [{ event, marker: null }],
        },
      ];
    });

    return [...grouped, ...plain].sort((a, b) => a.x - b.x);
  });

  let active = $state<number | null>(null);
  const target = $derived(active === null ? undefined : targets[active]);

  const targetXs = $derived(targets.map((item) => ({ ms: item.x })));

  // ! Drawn at 1:1 scale (`WIDTH`/`height` match the SVG's own CSS size), so the chart's own box
  // plus the local x/y gives the tip's point in the viewport, read fresh on every call.
  let svg = $state<SVGSVGElement>();

  const anchor = $derived.by(() => {
    const node = svg;
    const point = target;

    return {
      getBoundingClientRect: (): DOMRect => {
        const box = node?.getBoundingClientRect();

        return new DOMRect(
          (box?.left ?? 0) + (point?.x ?? 0),
          (box?.top ?? 0) + (point ? point.y - MARKER_RADIUS : 0),
          0,
          0,
        );
      },
    };
  });

  const nearestTarget = (x: number): number | null => {
    if (targets.length === 0) {
      return null;
    }

    const before = Math.max(0, lastIndexAtOrBefore(targetXs, x));
    const after = Math.min(targets.length - 1, before + 1);
    const nearest =
      Math.abs(targets[before].x - x) <= Math.abs(targets[after].x - x) ? before : after;
    // ! A group's dot is wider than a plain point: within its radius, it wins.
    const group = targets.findIndex(
      (item) => item.entries[0].marker !== null && Math.abs(item.x - x) <= MARKER_RADIUS,
    );

    return group >= 0 ? group : nearest;
  };

  let brushFrom = $state<number | null>(null);
  let brushTo = $state<number | null>(null);

  const clampX = (x: number): number => Math.max(PAD_LEFT, Math.min(PAD_LEFT + plotWidth, x));

  const localX = (event: PointerEvent): number =>
    event.clientX - (event.currentTarget as SVGElement).getBoundingClientRect().left;

  const onpointerdown = (event: PointerEvent): void => {
    if (event.button !== 0) {
      return;
    }

    const x = localX(event);

    (event.currentTarget as SVGElement).setPointerCapture(event.pointerId);
    brushFrom = clampX(x);
    brushTo = brushFrom;
    active = nearestTarget(x);
  };

  const onpointermove = (event: PointerEvent): void => {
    const x = localX(event);

    if (brushFrom !== null) {
      brushTo = clampX(x);
    }

    active = nearestTarget(x);
  };

  const zoomTo = (from: number, to: number): void => {
    onview(clampView({ start: from, end: to }, domain, VIEW_MIN_SPAN_MS));
  };

  // ! A click on a group of icons spreads it out: zoomed in around it, with room on each side.
  const zoomInto = (item: TargetType): void => {
    const room = Math.max(VIEW_MIN_SPAN_MS, (item.to - item.from) * 0.5);

    zoomTo(item.from - room, item.to + room);
  };

  const endBrush = (): void => {
    brushFrom = null;
    brushTo = null;
  };

  const onpointerup = (): void => {
    const from = brushFrom;
    const to = brushTo;

    endBrush();

    if (from === null || to === null) {
      return;
    }

    if (Math.abs(to - from) >= BRUSH_MIN_PX) {
      zoomTo(msOf(Math.min(from, to)), msOf(Math.max(from, to)));
      active = null;
    } else if (target && target.entries.length > 1) {
      zoomInto(target);
      active = null;
    }
  };

  // ! Escape first hides the tip, then leaves the zoom; with neither, it is left to the page (a dialog closes).
  const onkeydown = (event: KeyboardEvent): void => {
    const last = targets.length - 1;
    const focus = (index: number): boolean => {
      active = index;

      return true;
    };
    const moves: Record<string, () => boolean> = {
      ArrowLeft: () => focus(active === null ? last : Math.max(0, active - 1)),
      ArrowRight: () => focus(active === null ? last : Math.min(last, active + 1)),
      Home: () => focus(0),
      End: () => focus(last),
      Enter: () => {
        if (!target || target.entries.length < 2) {
          return false;
        }

        zoomInto(target);
        active = null;

        return true;
      },
      Escape: () => {
        if (active !== null) {
          active = null;

          return true;
        }

        if (view) {
          onview(null);

          return true;
        }

        return false;
      },
    };
    const move = moves[event.key];

    if (move && last >= 0 && move()) {
      event.preventDefault();
      event.stopPropagation();
    }
  };

  // ! Under two days, every balance read shows as a dot. The axis names days over a long span,
  // hours within one day, and both in between, so no two ticks read the same.
  const shortSpan = $derived(shown.end - shown.start < 2 * DAY_MS);
  const tickLabel = (ms: number): string => {
    const span = shown.end - shown.start;

    if (span >= TICK_DAYS_ONLY_SPAN_MS) {
      return formatDayMonth(ms);
    }

    return span < DAY_MS ? formatClock(ms) : `${formatDayMonth(ms)} ${formatClock(ms)}`;
  };

  // ! `tickLabel(shown.end)` stands in for every tick's label length: labels of one span share
  // the same digit/letter count give or take one, close enough to decide how many fit.
  const TICK_COUNT = $derived(axisLabelCount(tickLabel(shown.end).length, plotWidth, 6));

  const xTicks = $derived(
    Array.from(
      { length: TICK_COUNT },
      (_, i) => shown.start + ((shown.end - shown.start) * i) / (TICK_COUNT - 1),
    ),
  );

  const timeText = (item: TargetType): string => {
    if (item.from === item.to) {
      return formatShortDateTime(item.from);
    }

    const sameDay = formatDayMonth(item.from) === formatDayMonth(item.to);

    return `${formatShortDateTime(item.from)} – ${sameDay ? formatClock(item.to) : formatShortDateTime(item.to)}`;
  };

  // ! The Journal's own sentence for the event; `channelShown` skips the streamer the curve already names.
  const entryText = (event: MinerEventType): SentenceType =>
    eventText(event, { channelShown: true, linked: false, gameShown: false });

  const clusterTone = (items: CurveMarkedEventType[]): string => {
    const tone = items[0].marker.bg;

    return items.every((item) => item.marker.bg === tone) ? tone : "fill-foreground";
  };
</script>

<figure class="flex flex-col gap-2" bind:clientWidth={measuredWidth}>
  <!-- ! Focusable so the arrow keys walk the curve's events and Enter zooms in; the tip says which one. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
  <div
    class="relative rounded-sm focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
    role="group"
    tabindex="0"
    aria-label={ariaLabel}
    aria-describedby={target ? tooltipId : undefined}
    {onkeydown}
    onblur={() => (active = null)}
  >
    <svg
      bind:this={svg}
      width={WIDTH}
      {height}
      viewBox={`0 0 ${WIDTH} ${height}`}
      aria-hidden="true"
      class="block cursor-crosshair touch-pan-y text-muted-foreground select-none"
      {onpointerdown}
      {onpointermove}
      {onpointerup}
      onpointercancel={endBrush}
      onpointerleave={() => {
        if (brushFrom === null) {
          active = null;
        }
      }}
      ondblclick={() => onview(null)}
    >
      <defs>
        <clipPath id={clipId}>
          <rect x={PAD_LEFT} y={0} width={plotWidth} height={height - PAD_BOTTOM} />
        </clipPath>
      </defs>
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
      <g clip-path={`url(#${clipId})`}>
        {#if visiblePoints.length > 0}
          <path d={areaPath} class="fill-primary/15" />
          <path d={linePath} class="stroke-primary" fill="none" stroke-width="2" />
        {/if}
        {#if target}
          <line
            x1={target.x}
            x2={target.x}
            y1={PAD_TOP}
            y2={height - PAD_BOTTOM}
            stroke-dasharray="3 3"
            class="stroke-foreground/40"
          />
          {#if target.entries[0].marker === null}
            <circle
              cx={target.x}
              cy={target.y}
              r={HOVER_MARKER_RADIUS}
              class="fill-primary stroke-card"
              stroke-width="2"
            />
          {/if}
        {/if}
        {#if shortSpan}
          {#each targets as item (item.entries[0].event.id)}
            {#if item.entries[0].marker === null}
              <circle cx={item.x} cy={item.y} r={PLAIN_MARKER_RADIUS} class="fill-primary" />
            {/if}
          {/each}
        {/if}
        {#each clusters as cluster (cluster.items[0].event.id)}
          {@const y = yOf(balanceAt(points, cluster.items[0].ms))}
          {@const lit = target?.entries[0].event.id === cluster.items[0].event.id}
          <g class={["transition-opacity", target && !lit && "opacity-70"]}>
            {#if cluster.items.length === 1}
              {@const marker = cluster.items[0].marker}
              <circle
                cx={cluster.x}
                cy={y}
                r={MARKER_RADIUS}
                class={[marker.bg, "stroke-card"]}
                stroke-width="2"
              />
              <foreignObject
                x={cluster.x - ICON_SIZE / 2}
                y={y - ICON_SIZE / 2}
                width={ICON_SIZE}
                height={ICON_SIZE}
              >
                <div class="flex size-full items-center justify-center">
                  <Icon name={marker.icon} size={ICON_SIZE - 2} class="text-background" />
                </div>
              </foreignObject>
            {:else}
              <circle
                cx={cluster.x}
                cy={y}
                r={MARKER_RADIUS + 1}
                class={[clusterTone(cluster.items), "stroke-card"]}
                stroke-width="2"
              />
              <text
                x={cluster.x}
                y={y + 3.5}
                text-anchor="middle"
                class="fill-background text-[10px] font-bold"
              >
                {cluster.items.length}
              </text>
            {/if}
          </g>
        {/each}
        {#if brushFrom !== null && brushTo !== null && Math.abs(brushTo - brushFrom) > 0}
          <rect
            x={Math.min(brushFrom, brushTo)}
            y={PAD_TOP}
            width={Math.abs(brushTo - brushFrom)}
            height={plotHeight}
            class="fill-primary/15 stroke-primary/60"
            stroke-width="1"
          />
        {/if}
      </g>
      {#each xTicks as tick, i (tick)}
        <text
          x={xOf(tick)}
          y={height - 4}
          text-anchor={xTickAnchor(i === 0, i === xTicks.length - 1)}
          class="fill-current text-tiny"
        >
          {tickLabel(tick)}
        </text>
      {/each}
    </svg>
    {#if target && brushFrom === null}
      <ChartTooltip id={tooltipId} {anchor}>
        <p class="text-muted-foreground">{timeText(target)}</p>
        <p>
          <RichText
            text={t.stats_curve_tooltip_balance({
              points: pointsText(number(target.balance), target.entries[0]?.event.context.channel),
            })}
          />
        </p>
        <ul class="flex flex-col gap-1">
          {#each target.entries.slice(0, TOOLTIP_EVENTS_MAX) as { event, marker } (event.id)}
            <li class="flex items-start gap-1.5">
              {#if marker}
                <span class={["mt-px shrink-0", marker.text]}>
                  <Icon name={marker.icon} size={13} />
                </span>
              {/if}
              <Parts>
                <Part><span><RichText {...entryText(event)} /></span></Part>
                {#if target.entries.length > 1}
                  <Part class="text-muted-foreground">{formatClock(Date.parse(event.at))}</Part>
                {/if}
              </Parts>
            </li>
          {/each}
        </ul>
        {#if target.entries.length > TOOLTIP_EVENTS_MAX}
          <RichText
            text={t.stats_curve_tooltip_more({
              eventCount: strong(number(target.entries.length - TOOLTIP_EVENTS_MAX)),
            })}
          />
        {/if}
        {#if target.entries.length > 1}
          <p class="text-muted-foreground">{t.stats_curve_tooltip_zoom()}</p>
        {/if}
      </ChartTooltip>
    {/if}
  </div>
</figure>
