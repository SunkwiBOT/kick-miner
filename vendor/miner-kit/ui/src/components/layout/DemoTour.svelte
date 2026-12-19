<script lang="ts">
  import { AccountStatus } from "../../lib/bindings/AccountStatus";
  import { IconName } from "../../lib/icons.constants";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { app } from "../../lib/state/app.svelte";
  import { navigate } from "../../lib/state/router";
  import type { TourStepType } from "../../lib/state/page-views";
  import { Page } from "../../lib/state/state.constants";
  import RichText from "../ui/RichText.svelte";
  import { strong } from "../../lib/text.utils";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { untrack } from "svelte";
  import { on } from "svelte/events";

  type DemoTourPropsType = { open: boolean; onclose: () => void };

  let { open, onclose }: DemoTourPropsType = $props();

  const steps: TourStepType[] = [
    {
      page: Page.ACCOUNT,
      needsAccount: true,
      title: t.demo_tour_step_account_title,
      text: t.demo_tour_step_account_text,
    },
    {
      page: Page.ACCOUNT_DROPS,
      needsAccount: true,
      title: t.demo_tour_step_order_title,
      text: t.demo_tour_step_order_text,
    },
    {
      page: Page.STATS,
      needsAccount: false,
      title: t.demo_tour_step_stats_title,
      text: t.demo_tour_step_stats_text,
    },
    {
      page: Page.CATALOGUE,
      needsAccount: false,
      title: t.demo_tour_step_catalogue_title,
      text: t.demo_tour_step_catalogue_text,
    },
    {
      page: Page.SETTINGS,
      needsAccount: false,
      title: t.demo_tour_step_settings_title,
      text: t.demo_tour_step_settings_text,
    },
  ];

  let step = $state(0);
  let rect = $state<DOMRect | null>(null);
  let box = $state<HTMLDivElement | null>(null);

  const firstMiningAccountId = (): string | undefined =>
    app.snapshot?.accounts.find((a) => a.status === AccountStatus.MINING)?.id ??
    app.snapshot?.accounts[0]?.id;

  const measure = (): void => {
    const anchor = document.querySelector("header h1");

    rect = anchor instanceof HTMLElement ? anchor.getBoundingClientRect() : null;
  };

  const goTo = (index: number): void => {
    step = index;

    const current = steps[index];

    navigate(current.page, current.needsAccount ? firstMiningAccountId() : undefined);
    requestAnimationFrame(measure);
  };

  $effect(() => {
    if (open) {
      untrack(() => goTo(0));
    }
  });

  $effect(() => {
    if (!open) {
      return;
    }

    window.addEventListener("resize", measure);
    window.addEventListener("scroll", measure, true);
    box?.focus();

    // ! A click anywhere beside the tour or Escape, wherever the focus is, closes it like any popup.
    const offOutside = on(
      document,
      "pointerdown",
      (event) => {
        if (box && event.target instanceof Node && !box.contains(event.target)) {
          onclose();
        }
      },
      { capture: true },
    );
    const offEscape = on(window, "keydown", (event) => {
      if (event.key === "Escape") {
        event.stopPropagation();
        onclose();
      }
    });

    return () => {
      window.removeEventListener("resize", measure);
      window.removeEventListener("scroll", measure, true);
      offOutside();
      offEscape();
    };
  });

  const next = (): void => {
    if (step >= steps.length - 1) {
      onclose();
    } else {
      goTo(step + 1);
    }
  };

  const back = (): void => {
    if (step > 0) {
      goTo(step - 1);
    }
  };

  const onKeydown = (event: KeyboardEvent): void => {
    if (event.key === "ArrowRight" || event.key === "Enter") {
      next();
    } else if (event.key === "ArrowLeft") {
      back();
    }
  };

  const popoverLeft = $derived(
    rect ? Math.min(Math.max(8, rect.left), window.innerWidth - 328) : 0,
  );
</script>

{#if open && rect}
  <div
    bind:this={box}
    role="dialog"
    aria-modal="false"
    aria-label={steps[step].title()}
    tabindex="-1"
    onkeydown={onKeydown}
    class="fixed z-[60] w-80 max-w-[calc(100vw-1rem)] rounded-lg border bg-popover p-4 text-popover-foreground shadow-xl outline-none"
    style="top: {rect.bottom + 10}px; left: {popoverLeft}px"
  >
    <p class="text-hint font-medium text-muted-foreground">
      <RichText
        text={t.demo_tour_step_of({ step: strong(step + 1), total: strong(steps.length) })}
      />
    </p>
    <h2 class="mt-1 text-sm font-semibold">{steps[step].title()}</h2>
    <p class="mt-1 text-sm text-muted-foreground"><RichText text={steps[step].text()} /></p>
    <div class="mt-3 flex items-center justify-between gap-2">
      <TextButton
        label={t.demo_tour_skip()}
        icon={IconName.X}
        variant={ButtonVariant.GHOST}
        size={ButtonSize.SM}
        type={ButtonType.BUTTON}
        disabled={false}
        onclick={onclose}
      />
      <div class="flex gap-2">
        {#if step > 0}
          <TextButton
            label={t.demo_tour_back()}
            icon={IconName.ARROW_LEFT}
            variant={ButtonVariant.OUTLINE}
            size={ButtonSize.SM}
            type={ButtonType.BUTTON}
            disabled={false}
            onclick={back}
          />
        {/if}
        <TextButton
          label={step === steps.length - 1 ? t.demo_tour_done() : t.demo_tour_next()}
          icon={step === steps.length - 1 ? IconName.CHECK : IconName.ARROW_RIGHT}
          variant={ButtonVariant.PRIMARY}
          size={ButtonSize.SM}
          type={ButtonType.BUTTON}
          disabled={false}
          onclick={next}
        />
      </div>
    </div>
  </div>
{/if}
