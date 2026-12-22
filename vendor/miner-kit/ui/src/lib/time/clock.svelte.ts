import { ActivityPace, startActivityTimer } from "../state/activity.svelte";
import { SECOND_MS } from "./time.constants";

// ! A countdown's own clock, once a second until `until`: what the user watches, it keeps its pace
// behind another window (a sign-in finished on the platform's site), paused only when hidden.
export const secondClock = (
  until: () => number = () => Number.POSITIVE_INFINITY,
): { now: number } => {
  const clock = $state({ now: Date.now() });

  $effect(() => {
    const end = until();
    const now = Date.now();

    clock.now = now;

    if (end <= now) {
      return;
    }

    const stop = startActivityTimer(
      SECOND_MS,
      () => {
        clock.now = Date.now();

        if (clock.now >= end) {
          stop();
        }
      },
      ActivityPace.MOTION,
    );

    return stop;
  });

  return clock;
};
