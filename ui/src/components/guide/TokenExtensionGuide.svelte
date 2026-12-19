<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import {
    GUIDE_BROWSERS,
    GuideBrowser,
    TOKEN_EXTENSION_GUIDE_STEPS,
  } from "../../lib/guide/token-extension-guide.constants";
  import {
    getLoopedStep,
    getSecondsLeft,
    getTickDelay,
    STEP_GUIDE_STEP_MS,
  } from "../../lib/guide/step-guide.utils";
  import {
    activity,
    ActivityPace,
    ActivityState,
    startActivityTimer,
  } from "../../lib/state/activity.svelte";
  import { cn } from "$lib/utils";
  import BrowserLogos from "../accounts/BrowserLogos.svelte";
  import Icon from "../ui/Icon.svelte";
  import IconButton from "../ui/IconButton.svelte";
  import RichText from "../ui/RichText.svelte";
  import Tip from "../ui/Tip.svelte";
  import { strong } from "../../lib/text.utils";
  import { ButtonSize, ButtonVariant } from "../ui/button.constants";
  import TokenExtensionGuideStage from "./TokenExtensionGuideStage.svelte";

  const steps = TOKEN_EXTENSION_GUIDE_STEPS;

  let step = $state(0);
  let beatIndex = $state(0);
  let clickKey = $state(0);
  let pressed = $state(false);
  let playing = $state(true);
  let run = $state(0);
  let open = $state(false);
  // ! Firefox's steps for a Firefox user, the first listed store's for every other browser.
  let chosen = $state(
    GUIDE_BROWSERS.find(
      (choice) =>
        (choice.browser === GuideBrowser.FIREFOX) === navigator.userAgent.includes("Firefox"),
    ) ?? GUIDE_BROWSERS[0],
  );
  const browser = $derived(chosen.browser);

  let secondsLeft = $state(getSecondsLeft(STEP_GUIDE_STEP_MS, 0));

  // ! A motion, as every CSS animation: it plays while the window can be seen, focused or not,
  // and only while the guide is open.
  const animating = $derived(open && playing && activity.state !== ActivityState.HIDDEN);
  const current = $derived(steps[step]);
  // ! Clamped: `step` and `beatIndex` change together, but a new step's beats can be
  // shorter than the previous one's, for the one render before the effect below catches up.
  const beat = $derived(current.beats[Math.min(beatIndex, current.beats.length - 1)]);
  const counter = $derived(
    t.step_guide_counter({ current: strong(step + 1), total: strong(steps.length) }),
  );
  const captionText = $derived(current.caption());
  // ! The clicks of the step already made: all of them once paused, its settled state.
  const done = $derived(
    animating ? clickKey : current.beats.filter((stepBeat) => stepBeat.click).length,
  );

  const goToStep = (next: number): void => {
    step = next;
    beatIndex = 0;
    run += 1;
  };

  // ! Plans every beat of the current step (where the pointer goes, and when it clicks), and the
  // step's own end: one step always follows another while playing, whatever brought it there.
  $effect(() => {
    void run;
    const beats = steps[step].beats;

    if (!animating) {
      // ! Paused: its still image is the step's settled, already-clicked state.
      beatIndex = beats.length - 1;
      clickKey = 0;
      pressed = false;

      return;
    }

    beatIndex = 0;
    clickKey = 0;
    pressed = false;

    const timers = beats.slice(1).map((nextBeat, offset) => {
      const index = offset + 1;

      return window.setTimeout(() => {
        beatIndex = index;

        if (nextBeat.click) {
          clickKey += 1;
          pressed = true;
          window.setTimeout(() => (pressed = false), 150);
        }
      }, nextBeat.atMs);
    });
    const endTimer = window.setTimeout(() => {
      goToStep(getLoopedStep(step, 1, steps.length));
    }, STEP_GUIDE_STEP_MS);

    return () => {
      [...timers, endTimer].forEach((id) => window.clearTimeout(id));
    };
  });

  // ! The whole seconds left in the step, ticking once a second while it plays.
  $effect(() => {
    void run;
    void step;
    secondsLeft = getSecondsLeft(STEP_GUIDE_STEP_MS, 0);

    if (!animating) {
      return;
    }

    let elapsed = 0;

    const stop = startActivityTimer(
      () => getTickDelay(STEP_GUIDE_STEP_MS, elapsed),
      () => {
        elapsed = Math.min(STEP_GUIDE_STEP_MS, elapsed + getTickDelay(STEP_GUIDE_STEP_MS, elapsed));
        secondsLeft = getSecondsLeft(STEP_GUIDE_STEP_MS, elapsed);

        if (elapsed >= STEP_GUIDE_STEP_MS) {
          stop();
        }
      },
      ActivityPace.MOTION,
    );

    return stop;
  });
</script>

<div class="rounded-lg border border-input">
  <div class="flex items-center gap-2 px-3 py-1.5">
    <button
      type="button"
      class="flex min-w-0 flex-1 cursor-pointer items-center gap-2 py-0.5 text-left text-sm font-medium select-none"
      aria-expanded={open}
      aria-controls="token-extension-guide"
      onclick={() => (open = !open)}
    >
      <Icon
        name={IconName.DOWN}
        size={14}
        class={cn("transition-transform", !open && "-rotate-90")}
      />
      <span class="min-w-0">{t.login_extension_guide_toggle()}</span>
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
    <div id="token-extension-guide" class="border-t border-input px-3 py-3">
      <div class="flex flex-col gap-3">
        <TokenExtensionGuideStage
          {step}
          target={beat.target}
          caption={captionText}
          {clickKey}
          {done}
          {pressed}
          {browser}
          storeAddress={chosen.address}
        />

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
                {#if index < step}
                  <span class="absolute inset-0 rounded-full bg-primary pointer-events-none"></span>
                {:else if index === step}
                  {#key run}
                    <span
                      class="absolute inset-0 origin-left rounded-full bg-primary pointer-events-none"
                      style={playing
                        ? `animation: step-guide-fill ${STEP_GUIDE_STEP_MS}ms linear forwards;`
                        : "transform: scaleX(1);"}
                    ></span>
                  {/key}
                {/if}
              </li>
            {/each}
          </ol>
        </div>

        <div class="rounded-lg bg-brand-soft/60 px-3 py-2">
          <p class="text-sm">
            <RichText text={captionText} />
          </p>
        </div>

        {#if browser === GuideBrowser.FIREFOX}
          <p class="text-xs text-muted-foreground">{t.login_extension_guide_firefox_note()}</p>
        {/if}
        <p class="text-xs text-muted-foreground">{t.login_extension_guide_note()}</p>
      </div>
    </div>
  {/if}
</div>
