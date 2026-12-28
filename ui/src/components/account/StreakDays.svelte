<script lang="ts">
  import type { StreakViewType } from "../../lib/bindings/StreakViewType";
  import { StreakDayState } from "../../lib/bindings/StreakDayState";
  import {
    STREAK_DAY_VIEWS,
    streakMissed,
    streakRewardHeld,
    streakToday,
  } from "../../lib/accounts/streak.utils";
  import { number } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { ticker } from "../../lib/state/ticker.svelte";
  import { strong } from "../../lib/text.utils";
  import { KICK_URL } from "../../platform/platform.constants";
  import { cn } from "$lib/utils";
  import Icon from "../ui/Icon.svelte";
  import Notice from "../ui/Notice.svelte";
  import RichText from "../ui/RichText.svelte";
  import { NoticeTone } from "../ui/ui.constants";

  // ! `followed`: the account is being read. Paused or signed out, what today asks is out of date.
  type StreakDaysPropsType = { streak: StreakViewType; followed: boolean };

  let { streak, followed }: StreakDaysPropsType = $props();

  const missed = $derived(streakMissed(streak, ticker.now));
  const held = $derived(followed ? streakRewardHeld(streak, ticker.now) : null);
  const today = $derived(followed ? streakToday(streak, ticker.now) : null);
</script>

<div class="flex flex-col gap-2" data-streak>
  {#if streak.week.length > 0}
    <ol class="flex gap-1">
      {#each streak.week as day, index (index)}
        {@const view = STREAK_DAY_VIEWS[day.state]}
        <li class="flex min-w-0 flex-1 flex-col items-center gap-1" data-streak-day={day.state}>
          <span class={cn("h-2 w-full rounded-full", view.bar)}></span>
          <span
            class={cn(
              "text-tiny tabular-nums text-muted-foreground",
              day.state === StreakDayState.TODAY && "font-semibold text-foreground",
            )}
            aria-hidden="true"
          >
            {day.state === StreakDayState.MISSED ? "×" : number(day.number)}
          </span>
          <span class="sr-only">{view.label(number(day.number))}</span>
        </li>
      {/each}
    </ol>
  {/if}

  {#if missed}
    <Notice tone={NoticeTone.WARNING}>
      {#snippet body()}
        <span class="flex flex-col gap-1">
          <span><RichText text={missed} links={[{ label: "Kick", url: KICK_URL }]} /></span>
          {#if held}<span data-streak-held><RichText text={held} /></span>{/if}
        </span>
      {/snippet}
    </Notice>
  {:else if today?.late}
    <Notice tone={NoticeTone.WARNING} text={today.text} />
  {:else if today}
    <span class="flex items-center gap-1.5 text-hint text-muted-foreground" data-streak-today>
      {#if today.done}
        <span class="shrink-0 text-success-emphasis"><Icon name={IconName.CHECK} size={14} /></span>
      {/if}
      <span><RichText text={today.text} /></span>
    </span>
  {/if}

  <span class="text-hint text-muted-foreground" data-streak-recharges>
    <RichText text={t.streak_recharges({ count: strong(number(streak.recharges)) })} />
    {#if streak.recharges > 0 && !missed}
      <span class="block text-tiny">{t.streak_recharges_hint()}</span>
    {/if}
  </span>
</div>
