import type { StreakViewType } from "../bindings/StreakViewType";
import { StreakDayState } from "../bindings/StreakDayState";
import { number } from "../format.utils";
import { t } from "../i18n/i18n.svelte";
import { linkMarker, strong } from "../text.utils";
import { formatClock, formatDate, formatShortDateTime } from "../time/time.utils";

type StreakDayViewType = {
  label: (day: string) => string;
  bar: string;
};

export const STREAK_DAY_VIEWS: Record<StreakDayState, StreakDayViewType> = {
  [StreakDayState.KEPT]: { label: (day) => t.streak_day_kept({ day }), bar: "bg-orange-500" },
  [StreakDayState.RECHARGED]: {
    label: (day) => t.streak_day_recharged({ day }),
    bar: "bg-orange-500/50",
  },
  [StreakDayState.MISSED]: { label: () => t.streak_day_missed(), bar: "bg-destructive" },
  [StreakDayState.TODAY]: {
    label: (day) => t.streak_day_today({ day }),
    bar: "ring-1 ring-orange-500 ring-inset",
  },
  [StreakDayState.COMING]: { label: (day) => t.streak_day_coming({ day }), bar: "bg-muted" },
};

export type StreakTodayType = { text: string; done: boolean; late: boolean };

// ! Kick's day ends at midnight UTC: often another day here, then named with its hour.
const moment = (iso: string, now: number): string =>
  formatDate(iso, true) === formatDate(now, true) ? formatClock(iso) : formatShortDateTime(iso);

// ! `null` once Kick's day is over and the next one not read yet.
export const streakToday = (streak: StreakViewType, now: number): StreakTodayType | null => {
  if (now >= Date.parse(streak.day_ends_at)) {
    return null;
  }

  if (streak.today_done) {
    return { text: t.streak_today_done(), done: true, late: false };
  }

  const time = strong(moment(streak.day_ends_at, now));
  const late = now >= Date.parse(streak.warn_at);

  if (streak.minutes_left === undefined) {
    return { text: t.streak_today_pending({ time }), done: false, late };
  }

  return {
    text:
      streak.minutes_left > 0
        ? t.streak_today_left({ minutes: strong(number(streak.minutes_left)), time })
        : t.streak_today_ready({ time }),
    done: false,
    late,
  };
};

// ! A missed day comes before anything today asks: only recharges save the streak. `null` without
// one, or once Kick's day is over and the next one not read yet.
export const streakMissed = (streak: StreakViewType, now: number): string | null =>
  streak.missed_days === undefined || now >= Date.parse(streak.day_ends_at)
    ? null
    : t.streak_missed({ count: strong(number(streak.missed_days)), kick: linkMarker(0) });

export const streakRewardHeld = (streak: StreakViewType, now: number): string | null =>
  streak.reward_held_until === undefined || now >= Date.parse(streak.reward_held_until)
    ? null
    : t.streak_reward_held({ time: strong(moment(streak.reward_held_until, now)) });
