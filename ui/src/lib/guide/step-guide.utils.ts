import type { StoreBrowser } from "../browsers/store-browser.constants";

// ! How long a step of an animated guide plays before moving to the next, in ms.
export const STEP_GUIDE_STEP_MS = 4200;

// ! A point on the stage, as a share of its width and height (0 to 1 each way).
export type GuidePointType = { x: number; y: number };

// ! One beat of a step: when it starts (ms from the step's start), which drawn
// element the pointer goes to (and rings), and whether it clicks there once
// arrived. The stage places the pointer on that element's own box.
export type StepGuideBeatType = {
  atMs: number;
  target: string;
  click?: boolean;
};

export type StepGuideStepType = {
  // ! The caption under the stage, which also names the stage for a screen reader.
  caption: () => string;
  beats: readonly StepGuideBeatType[];
};

// ! The step `offset` steps away, looping at both ends.
export const getLoopedStep = (step: number, offset: number, stepCount: number): number =>
  stepCount > 0 ? (((step + offset) % stepCount) + stepCount) % stepCount : 0;

// ! Index of the beat on screen `elapsedMs` into a step: the last one that
// already started (0 while before the first, which a step always starts
// with).
export const getBeatIndexAt = (beats: readonly StepGuideBeatType[], elapsedMs: number): number => {
  let index = 0;

  for (let i = 1; i < beats.length; i += 1) {
    if (beats[i].atMs <= elapsedMs) {
      index = i;
    }
  }

  return index;
};

// ! Whole seconds left before the step ends, 1 at least while it still plays.
export const getSecondsLeft = (durationMs: number, elapsedMs: number): number =>
  Math.max(1, Math.ceil((durationMs - elapsedMs) / 1000));

// ! How long the pointer stays pressed after a click, in ms.
export const STEP_GUIDE_PRESS_MS = 150;

// ! The clicks of a step already made `elapsedMs` into it.
export const getClicksDone = (beats: readonly StepGuideBeatType[], elapsedMs: number): number =>
  beats.filter((beat) => beat.click && beat.atMs <= elapsedMs).length;

// ! Whether the pointer is pressed `elapsedMs` into a step: right after one of its clicks.
export const isPressedAt = (beats: readonly StepGuideBeatType[], elapsedMs: number): boolean =>
  beats.some(
    (beat) => beat.click && elapsedMs >= beat.atMs && elapsedMs < beat.atMs + STEP_GUIDE_PRESS_MS,
  );

// ! Where the pointer rests on `element`: its middle, as a point on `stage`.
export const pointOn = (stage: HTMLElement, element: HTMLElement): GuidePointType => {
  const frame = stage.getBoundingClientRect();
  const box = element.getBoundingClientRect();

  return {
    x: (box.left + box.width / 2 - frame.left) / frame.width,
    y: (box.top + box.height / 2 - frame.top) / frame.height,
  };
};

// ! What a guide hands its stage to draw: the step, where the pointer rests, the clicks of the
// step already made, and the browser drawn.
export type StepGuideFrameType = {
  step: number;
  target: string;
  caption: string;
  done: number;
  pressed: boolean;
  browser: StoreBrowser;
};

// ! The ring around the drawn element the pointer rests on.
export const guideRing = (target: string, name: string): string =>
  target === name ? "rounded-xs outline-2 outline-offset-2 outline-primary" : "";
