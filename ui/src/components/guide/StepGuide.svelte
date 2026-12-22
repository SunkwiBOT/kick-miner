<script lang="ts">
  import type { Snippet } from "svelte";

  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { StoreBrowser } from "../../lib/browsers/store-browser.constants";
  import { GUIDE_BROWSERS } from "../../lib/guide/step-guide.constants";
  import {
    getBeatIndexAt,
    getClicksDone,
    getLoopedStep,
    getSecondsLeft,
    isPressedAt,
    STEP_GUIDE_STEP_MS,
    type StepGuideFrameType,
    type StepGuideStepType,
  } from "../../lib/guide/step-guide.utils";
  import { activity, ActivityState } from "../../lib/state/activity.svelte";
  import { cn } from "$lib/utils";
  import BrowserLogos from "../accounts/BrowserLogos.svelte";
  import Icon from "../ui/Icon.svelte";
  import IconButton from "../ui/IconButton.svelte";
  import RichText from "../ui/RichText.svelte";
  import Tip from "../ui/Tip.svelte";
  import { strong } from "../../lib/text.utils";
  import { ButtonSize, ButtonVariant } from "../ui/button.constants";

  // ! An animated guide behind a line that opens it: its steps play in a loop, each one's beats
  // moving and clicking the pointer the `stage` draws, with the browser picked in the line.
  // `note` says what the drawing is. `open`: shown already, as a preview shows it.
  type StepGuidePropsType = {
    toggle: string;
    steps: readonly StepGuideStepType[];
    note: string;
    stage: Snippet<[StepGuideFrameType]>;
    open?: boolean;
  };

  let { toggle, steps, note, stage, open = $bindable(false) }: StepGuidePropsType = $props();

  const bodyId = $props.id();

  let step = $state(0);
  // ! How far into the current step it has played, in ms: the pointer, its clicks, the countdown
  // and the step's bar all read it, so pausing freezes them together and playing resumes them.
  let elapsed = $state(0);
  let playing = $state(true);
  // ! Firefox's steps for a Firefox user, the first listed store's for every other browser.
  let chosen = $state(
    GUIDE_BROWSERS.find(
      (choice) =>
        (choice.browser === StoreBrowser.FIREFOX) === navigator.userAgent.includes("Firefox"),
    ) ?? GUIDE_BROWSERS[0],
  );
  const browser = $derived(chosen.browser);

  // ! A motion, as every CSS animation: it plays while the window can be seen, focused or not,
  // and only while the guide is open.
  const animating = $derived(open && playing && activity.state !== ActivityState.HIDDEN);
  const current = $derived(steps[step]);
  const beat = $derived(current.beats[getBeatIndexAt(current.beats, elapsed)]);
  const done = $derived(getClicksDone(current.beats, elapsed));
  const pressed = $derived(isPressedAt(current.beats, elapsed));
  const secondsLeft = $derived(getSecondsLeft(STEP_GUIDE_STEP_MS, elapsed));
  const filled = $derived(Math.min(1, elapsed / STEP_GUIDE_STEP_MS));
  const counter = $derived(
    t.step_guide_counter({ current: strong(step + 1), total: strong(steps.length) }),
  );
  const captionText = $derived(current.caption());

  // ! A step jumped to starts from its beginning.
  const goToStep = (next: number): void => {
    step = next;
    elapsed = 0;
  };

  // ! One frame at a time while playing: the step's time moves on by the frame's own duration,
  // and at its end the next step starts, whatever brought the guide there.
  $effect(() => {
    if (!animating) {
      return;
    }

    let last = performance.now();
    let frame = window.requestAnimationFrame(function tick(now: number): void {
      const next = elapsed + (now - last);

      last = now;

      if (next >= STEP_GUIDE_STEP_MS) {
        goToStep(getLoopedStep(step, 1, steps.length));
      } else {
        elapsed = next;
      }

      frame = window.requestAnimationFrame(tick);
    });

    return () => window.cancelAnimationFrame(frame);
  });
</script>

<div class="rounded-lg border border-input">
  <div class="flex items-center gap-2 px-3 py-1.5">
    <button
      type="button"
      class="flex min-w-0 flex-1 cursor-pointer items-center gap-2 py-0.5 text-left text-sm font-medium select-none"
      aria-expanded={open}
      aria-controls={bodyId}
      onclick={() => (open = !open)}
    >
      <Icon
        name={IconName.DOWN}
        size={14}
        class={cn("transition-transform", !open && "-rotate-90")}
      />
      <span class="min-w-0">{toggle}</span>
    </button>
    <!-- ! Which browser the steps show: picking one opens them. -->
    <div class="flex shrink-0 items-center gap-1" role="group">
      {#each GUIDE_BROWSERS as choice (choice.browser)}
        <Tip text={choice.label()}>
          {#snippet children(props)}
            <button
              {...props}
              type="button"
              class={cn(
                "grid size-7 cursor-pointer place-items-center rounded-md border transition-colors",
                browser === choice.browser
                  ? "border-primary bg-primary/10"
                  : "border-transparent opacity-60 hover:bg-muted hover:opacity-100",
              )}
              aria-pressed={browser === choice.browser}
              aria-label={choice.label()}
              onclick={() => {
                chosen = choice;
                open = true;
              }}
            >
              <BrowserLogos logos={[choice.logo]} named={false} />
            </button>
          {/snippet}
        </Tip>
      {/each}
    </div>
  </div>
  <!-- ! Mounted only while open: its timers never run behind a closed line. -->
  {#if open}
    <div id={bodyId} class="border-t border-input px-3 py-3">
      <div class="flex flex-col gap-3">
        {@render stage({
          step,
          target: beat.target,
          caption: captionText,
          done,
          pressed,
          browser,
        })}

        <div class="flex flex-wrap items-center gap-x-3 gap-y-2">
          <div class="flex items-center gap-1.5">
            <IconButton
              icon={IconName.ARROW_LEFT}
              label={t.step_guide_previous()}
              busy={false}
              disabled={false}
              variant={ButtonVariant.OUTLINE}
              size={ButtonSize.SM}
              onclick={() => goToStep(getLoopedStep(step, -1, steps.length))}
            />
            <IconButton
              icon={playing ? IconName.PAUSE : IconName.PLAY}
              label={playing ? t.step_guide_pause() : t.step_guide_play()}
              busy={false}
              disabled={false}
              variant={ButtonVariant.OUTLINE}
              size={ButtonSize.SM}
              onclick={() => (playing = !playing)}
            />
            <IconButton
              icon={IconName.ARROW_RIGHT}
              label={t.step_guide_next()}
              busy={false}
              disabled={false}
              variant={ButtonVariant.OUTLINE}
              size={ButtonSize.SM}
              onclick={() => goToStep(getLoopedStep(step, 1, steps.length))}
            />
            {#if playing}
              <span
                class="min-w-[3ch] text-xs text-muted-foreground tabular-nums"
                aria-hidden="true"
              >
                <RichText text={t.step_guide_seconds_left({ seconds: strong(secondsLeft) })} />
              </span>
            {/if}
          </div>
          <span class="text-sm font-medium tabular-nums"><RichText text={counter} /></span>
          <ol aria-label={t.step_guide_list_label()} class="flex min-w-16 flex-1 gap-1">
            {#each steps as _, index (index)}
              <li class="relative h-1 flex-1 rounded-full bg-foreground/15">
                <button
                  type="button"
                  class="absolute -inset-y-2.5 inset-x-0 z-10 cursor-pointer"
                  aria-current={index === step ? "step" : undefined}
                  aria-label={t.step_guide_counter({ current: index + 1, total: steps.length })}
                  onclick={() => goToStep(index)}
                ></button>
                <!-- ! Done steps full, the current one filling as it plays, the next ones empty. -->
                <span
                  class="absolute inset-0 origin-left rounded-full bg-primary pointer-events-none"
                  style:transform="scaleX({index < step ? 1 : index === step ? filled : 0})"
                ></span>
              </li>
            {/each}
          </ol>
        </div>

        <div class="rounded-lg bg-brand-soft/60 px-3 py-2">
          <p class="text-sm">
            <RichText text={captionText} />
          </p>
        </div>

        {#if browser === StoreBrowser.FIREFOX}
          <p class="text-xs text-muted-foreground">{t.login_extension_guide_firefox_note()}</p>
        {/if}
        <p class="text-xs text-muted-foreground">{note}</p>
      </div>
    </div>
  {/if}
</div>
