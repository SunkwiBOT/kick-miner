import { getCurrentWindow } from "@tauri-apps/api/window";

import { TauriCommand } from "../api/api.constants";
import { invoke, isTauri } from "../api/tauri";

// ! Where the window stands, from the liveliest down: in front and focused; visible behind another
// window (a second screen); minimized, hidden in the tray or in a background tab. The farming never
// slows (it runs server-side): only the UI that watches it does.
export enum ActivityState {
  ACTIVE = "ACTIVE",
  UNFOCUSED = "UNFOCUSED",
  HIDDEN = "HIDDEN",
}

const LIVELINESS: Record<ActivityState, number> = {
  [ActivityState.HIDDEN]: 0,
  [ActivityState.UNFOCUSED]: 1,
  [ActivityState.ACTIVE]: 2,
};

// ! A visible but unfocused window runs every UI loop this many times slower.
export const ACTIVITY_SLOWDOWN_FACTOR = 10;

export const activity = $state({ state: ActivityState.ACTIVE });

type ActivityListenerType = (state: ActivityState, previous: ActivityState) => void;

const listeners = new Set<ActivityListenerType>();

// ! For code that cannot read `activity.state` reactively (outside a component or `$effect`): the
// one place every such consumer plugs into instead of its own visibility or focus listeners.
export const onActivityChange = (listener: ActivityListenerType): (() => void) => {
  listeners.add(listener);

  return () => {
    listeners.delete(listener);
  };
};

export const livelier = (next: ActivityState, previous: ActivityState): boolean =>
  LIVELINESS[next] > LIVELINESS[previous];

let minimized = false;

const computeState = (): ActivityState => {
  if (document.visibilityState !== "visible" || minimized) {
    return ActivityState.HIDDEN;
  }

  return document.hasFocus() ? ActivityState.ACTIVE : ActivityState.UNFOCUSED;
};

const setState = (next: ActivityState): void => {
  const previous = activity.state;

  if (previous === next) {
    return;
  }

  activity.state = next;

  document.documentElement.toggleAttribute("data-activity-hidden", next === ActivityState.HIDDEN);

  // ! A hidden desktop window holds the backend's snapshot pushes, as one hidden in the tray does.
  if (isTauri() && (next === ActivityState.HIDDEN || previous === ActivityState.HIDDEN)) {
    void invoke(TauriCommand.SET_WINDOW_SHOWN, { shown: next !== ActivityState.HIDDEN });
  }

  for (const listener of listeners) {
    listener(next, previous);
  }
};

const sync = (): void => setState(computeState());

document.addEventListener("visibilitychange", sync);
window.addEventListener("focus", sync);
window.addEventListener("blur", sync);

// ! A page that starts hidden (a background tab) gets no event until it is shown: read once. Only
// hidden: a page in a frame is never focused at load, it must not start slowed.
if (document.visibilityState !== "visible") {
  sync();
}

// ! The DOM events above do not tell a minimized or tray-hidden Tauri window on every OS: the
// window's own state does, read at start too (a window started in the tray).
if (isTauri()) {
  const win = getCurrentWindow();

  const readWindow = async (): Promise<void> => {
    const [isMinimized, isVisible] = await Promise.all([win.isMinimized(), win.isVisible()]);

    minimized = isMinimized || !isVisible;
    sync();
  };

  void readWindow();
  void win.onFocusChanged(() => void readWindow());
  void win.onResized(() => void readWindow());
}

// ! How a UI loop follows the window. REFRESH (a poll, a clock): ten times slower when unfocused,
// paused when hidden, and run at once on any return to a livelier state. MOTION (a rotation, an
// animation): runs while the window can be seen, focused or not, as every CSS animation, paused
// only when hidden, and resumes without jumping ahead.
export enum ActivityPace {
  REFRESH = "REFRESH",
  MOTION = "MOTION",
}

// ! The delay of a loop of `baseMs` in the current state, `null` while it is paused.
export const activityDelay = (baseMs: number, pace: ActivityPace): number | null => {
  if (activity.state === ActivityState.ACTIVE) {
    return baseMs;
  }

  if (activity.state === ActivityState.HIDDEN) {
    return null;
  }

  return pace === ActivityPace.REFRESH ? baseMs * ACTIVITY_SLOWDOWN_FACTOR : baseMs;
};

// ! The one UI loop: `tick` every `baseMs` (read again before each wait), paced by `pace`. Returns
// its stop; every repeating timer of the interface goes through it.
export const startActivityTimer = (
  baseMs: number | (() => number),
  tick: () => void,
  pace: ActivityPace,
): (() => void) => {
  let timer: ReturnType<typeof setTimeout> | undefined;
  let stopped = false;
  const base = typeof baseMs === "number" ? () => baseMs : baseMs;

  const schedule = (): void => {
    clearTimeout(timer);
    timer = undefined;

    const delay = activityDelay(base(), pace);

    if (delay !== null) {
      timer = setTimeout(() => {
        tick();

        // ! A tick may stop its own loop.
        if (!stopped) {
          schedule();
        }
      }, delay);
    }
  };

  const unsubscribe = onActivityChange((state, previous) => {
    if (pace === ActivityPace.REFRESH && livelier(state, previous)) {
      tick();
    }

    if (!stopped) {
      schedule();
    }
  });

  schedule();

  return () => {
    stopped = true;
    clearTimeout(timer);
    unsubscribe();
  };
};
