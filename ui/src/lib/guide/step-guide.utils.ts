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

// ! Time, in ms, until the seconds left next changes.
export const getTickDelay = (durationMs: number, elapsedMs: number): number => {
  const left = durationMs - elapsedMs;
  const intoSecond = left % 1000;

  return intoSecond === 0 ? 1000 : intoSecond;
};
