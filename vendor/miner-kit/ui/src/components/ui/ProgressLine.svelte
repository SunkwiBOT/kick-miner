<script lang="ts">
  import { Progress } from "$lib/components/ui/progress";
  import { cn } from "$lib/utils";
  import { number, percent } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { plainText, strong } from "../../lib/text.utils";
  import LiveText from "./LiveText.svelte";
  import Part from "./Part.svelte";
  import Parts from "./Parts.svelte";
  import RichText from "./RichText.svelte";
  import {
    PROGRESS_COUNT_CLASSES,
    ProgressFill,
    ProgressLayout,
    ProgressLook,
  } from "./ui.constants";

  // ! Without a `label`, a count of minutes: the minutes still to watch follow it.
  type ProgressLinePropsType = {
    current: number;
    required: number;
    label?: string;
    // ! What a full bar says beside its count, the count kept written: a goal whose full bar is a
    // moment to act (the support pass), never « Done » in its place.
    reached?: string;
    layout: ProgressLayout;
    look: ProgressLook;
    fill?: ProgressFill;
  };

  let {
    current,
    required,
    label,
    reached,
    layout,
    look,
    fill = ProgressFill.PRIMARY,
  }: ProgressLinePropsType = $props();

  const beside = $derived(layout === ProgressLayout.BESIDE);

  const value = $derived(percent(current, required));
  const done = $derived(required > 0 && current >= required);

  // ! The completion plays only when this bar was seen below its count: one already done when it
  // mounts shows the done state still, however often it is shown again.
  let seenBelow = $state(false);

  $effect(() => {
    if (!done) {
      seenBelow = true;
    }
  });

  const completing = $derived(done && seenBelow);

  // ! Whole minutes, rounded down: a count a fraction short of its end never reads as reached.
  const watched = $derived(Math.floor(current));

  const text = $derived(
    label ??
      t.campaign_progress({ current: strong(number(watched)), required: strong(number(required)) }),
  );

  const spoken = $derived(plainText(text));

  const whole = $derived(strong(number(required)));

  const counted = $derived({
    text,
    widest: [t.campaign_progress({ current: whole, required: whole })],
  });

  const remaining = $derived(
    label === undefined && !done
      ? {
          text: t.dashboard_remaining({
            minutes: strong(number(Math.max(0, required - watched))),
          }),
          widest: [t.dashboard_remaining({ minutes: whole })],
        }
      : null,
  );
</script>

<span
  class={cn(
    "flex w-full gap-x-2 gap-y-1",
    beside ? "items-center" : "flex-col",
    layout === ProgressLayout.CENTRED && "items-center",
  )}
  data-progress-line
  data-fill={fill}
  data-active={look === ProgressLook.MINED && !done ? "" : undefined}
  data-idle={look === ProgressLook.IDLE && !done ? "" : undefined}
  data-done={done ? "" : undefined}
  data-completing={completing ? "" : undefined}
  data-keeps-count={reached === undefined ? undefined : ""}
>
  <!-- ! A count toward premium days is the taller bar, as in the support row it belongs to. -->
  <span
    class={cn(
      "relative",
      fill === ProgressFill.PREMIUM ? "h-2" : "h-1.5",
      beside ? "min-w-16 flex-1" : "w-full",
    )}
    style:--progress={value}
  >
    <!-- ! A border of its own, never only its background colour: a row's hover or selected tint
         can land on the exact same grey as the track, and without it the track would vanish into
         the row, leaving only the fill floating. -->
    <Progress {value} class="h-full border border-border-strong" aria-label={spoken}>
      <span class="progress-stripes" aria-hidden="true"><span></span></span>
      <span class="progress-done" aria-hidden="true"></span>
      <span class="progress-blink" aria-hidden="true"></span>
    </Progress>
    <span class="progress-edge" aria-hidden="true">
      <span class="progress-head">
        <span class="progress-glow"></span>
        <span class="progress-ring"></span>
      </span>
    </span>
  </span>
  <!-- ! With the minutes left, the count may wrap after its « · » rather than squeeze the bar. -->
  <span
    class={cn(
      reached === undefined
        ? "grid text-muted-foreground tabular-nums"
        : "flex flex-wrap items-center gap-x-2 gap-y-1 text-muted-foreground tabular-nums",
      remaining === null ? "shrink-0" : "min-w-0",
      PROGRESS_COUNT_CLASSES[layout],
    )}
  >
    {#if !done || completing || reached !== undefined}
      <span
        class="progress-count min-w-0"
        aria-hidden={done && reached === undefined ? "true" : undefined}
      >
        {#if remaining === null}
          <RichText {text} />
        {:else}
          <Parts
            class={layout === ProgressLayout.CENTRED ? "[&>.parts-row]:justify-center" : undefined}
          >
            <Part><LiveText live={counted} /></Part>
            <Part data-progress-remaining><LiveText live={remaining} /></Part>
          </Parts>
        {/if}
      </span>
    {/if}
    {#if done}
      <span
        class="progress-check inline-flex items-center gap-1 font-semibold text-success-emphasis"
      >
        <svg
          viewBox="0 0 24 24"
          class="size-3.5"
          fill="none"
          stroke="currentColor"
          stroke-width="2.5"
          stroke-linecap="round"
          stroke-linejoin="round"
          aria-hidden="true"
        >
          <path d="M20 6 9 17l-5-5" pathLength="1" />
        </svg>
        {reached ?? t.progress_done()}
      </span>
    {/if}
  </span>
</span>

<style>
  /* ! The glow and the indicator share this colour, the generic accent unless a reward type
     overrides it below. */
  [data-progress-line] {
    --progress-fill-color: var(--primary);
    /* ! The dot riding the fill's tip: its disc (2.5 px radius, 1.15 times that at the top of its
       pulse) fits inside, only its glow spreads past it. */
    --progress-head: 6px;
  }

  /* ! Every layer below moves by transform or opacity only, and a still bar hides its effects. */
  .progress-count,
  .progress-check {
    grid-area: 1 / 1;
  }

  /* ! The head travels the track less its own size: flush with the track's start at 0 %, with its
     end at 100 %, never past either, whatever the bar's width or direction. */
  .progress-edge {
    position: absolute;
    inset-block: 0;
    inset-inline-start: 0;
    inset-inline-end: var(--progress-head);
    pointer-events: none;
    transform: translateX(calc((var(--progress) - 100) * 1% * var(--progress-dir)));
    transition: transform var(--progress-fill-duration) var(--progress-fill-ease);
  }

  @starting-style {
    .progress-edge {
      transform: translateX(calc(-100% * var(--progress-dir)));
    }
  }

  .progress-head {
    position: absolute;
    top: 50%;
    inset-inline-start: 100%;
    width: var(--progress-head);
    height: var(--progress-head);
    margin-top: calc(var(--progress-head) / -2);
  }

  /* ! The filled part of the indicator, its end: the stripes never slide off-screen. */
  .progress-stripes {
    display: none;
    position: absolute;
    inset-block: 0;
    inset-inline-end: 0;
    width: calc(var(--progress) * 1%);
    overflow: hidden;
    border-radius: inherit;
  }

  .progress-stripes > span {
    --stripe: color-mix(in oklab, var(--primary-foreground) 18%, transparent);
    position: absolute;
    inset-block: 0;
    inset-inline-start: -12px;
    inset-inline-end: 0;
    background-image: linear-gradient(
      calc(90deg + 45deg * var(--progress-dir)),
      var(--stripe) 25%,
      transparent 25% 50%,
      var(--stripe) 50% 75%,
      transparent 75%
    );
    background-size: 12px 12px;
    animation: progress-stripes 1.6s linear infinite;
  }

  .progress-glow {
    display: none;
    position: absolute;
    top: 50%;
    left: 50%;
    width: 16px;
    height: 16px;
    margin: -8px;
    border-radius: 50%;
    background: radial-gradient(
      circle,
      color-mix(in oklab, var(--progress-fill-color) 20%, white) 0 1.5px,
      color-mix(in oklab, var(--progress-fill-color) 85%, transparent) 2.5px,
      color-mix(in oklab, var(--progress-fill-color) 30%, transparent) 5px,
      transparent 8px
    );
    animation: progress-glow 1.8s cubic-bezier(0.45, 0, 0.55, 1) infinite alternate;
  }

  /* ! The gradient spans the filled part alone: the indicator is the bar's whole width slid back, so
     its background is the shown share, from its end, and grows with it. */
  [data-fill="PREMIUM"] :global([data-slot="progress-indicator"]) {
    background: linear-gradient(
        calc(90deg * var(--progress-dir)),
        var(--progress-premium-from),
        var(--progress-premium-to)
      )
      calc(50% + 50% * var(--progress-dir)) / calc(var(--progress) * 1%) 100% no-repeat;
    transition:
      transform var(--progress-fill-duration) var(--progress-fill-ease),
      background-size var(--progress-fill-duration) var(--progress-fill-ease);
  }

  /* ! The reward type's own colour (the Drops / Badges / Channel points palette), so a bar reads as
     the same kind of reward as the badges and icons around it, not the app's generic accent. */
  [data-fill="DROPS"] {
    --progress-fill-color: var(--drops-emphasis);
  }

  [data-fill="BADGES"] {
    --progress-fill-color: var(--badges-emphasis);
  }

  [data-fill="POINTS"] {
    --progress-fill-color: var(--points-emphasis);
  }

  [data-fill="DROPS"] :global([data-slot="progress-indicator"]),
  [data-fill="BADGES"] :global([data-slot="progress-indicator"]),
  [data-fill="POINTS"] :global([data-slot="progress-indicator"]) {
    background: var(--progress-fill-color);
  }

  [data-idle] :global([data-slot="progress-indicator"]) {
    background: var(--muted-foreground);
  }

  [data-active] .progress-stripes,
  [data-active] .progress-glow {
    display: block;
  }

  /* ! Done, the fill is green and the count a check. Reached while shown, the fill blinks white
     and turns green, a ring leaves the tip and the check is drawn, once the fill reaches its end. */
  .progress-done,
  .progress-blink,
  .progress-ring {
    display: none;
    position: absolute;
    pointer-events: none;
  }

  .progress-done,
  .progress-blink {
    inset: 0;
    border-radius: inherit;
  }

  .progress-done {
    background: var(--success-emphasis);
  }

  .progress-blink {
    background: white;
    opacity: 0;
  }

  .progress-ring {
    top: 50%;
    left: 50%;
    width: 18px;
    height: 18px;
    margin: -9px;
    border: 2px solid var(--success-emphasis);
    border-radius: 50%;
    opacity: 0;
  }

  [data-done] .progress-done {
    display: block;
  }

  [data-completing] .progress-done {
    animation: progress-done 320ms ease var(--progress-fill-duration) backwards;
  }

  [data-completing] .progress-blink {
    display: block;
    animation: progress-blink 450ms var(--progress-fill-ease) var(--progress-fill-duration);
  }

  [data-completing] .progress-ring {
    display: block;
    animation: progress-ring 650ms var(--progress-fill-ease) var(--progress-fill-duration);
  }

  [data-completing]:not([data-keeps-count]) .progress-count {
    animation: progress-count-out 200ms var(--progress-fill-ease) var(--progress-fill-duration)
      forwards;
  }

  [data-completing] .progress-check {
    animation: progress-check-in 220ms var(--progress-fill-ease)
      calc(var(--progress-fill-duration) + 120ms) backwards;
  }

  .progress-check path {
    stroke-dasharray: 1;
  }

  [data-completing] .progress-check path {
    animation: progress-check-draw 320ms var(--progress-fill-ease)
      calc(var(--progress-fill-duration) + 200ms) backwards;
  }

  @keyframes progress-stripes {
    to {
      transform: translateX(calc(12px * var(--progress-dir)));
    }
  }

  @keyframes progress-glow {
    from {
      opacity: 0.25;
      transform: scale(0.7);
    }
    to {
      opacity: 1;
      transform: scale(1.15);
    }
  }

  @keyframes progress-done {
    from {
      opacity: 0;
    }
  }

  @keyframes progress-blink {
    30% {
      opacity: 0.55;
    }
  }

  @keyframes progress-ring {
    from {
      opacity: 0.9;
      transform: scale(0.4);
    }
    to {
      opacity: 0;
      transform: scale(2.6);
    }
  }

  @keyframes progress-count-out {
    to {
      opacity: 0;
      transform: translateY(-40%);
    }
  }

  @keyframes progress-check-in {
    from {
      opacity: 0;
      transform: scale(0.9);
    }
  }

  @keyframes progress-check-draw {
    from {
      stroke-dashoffset: 1;
    }
  }
</style>
