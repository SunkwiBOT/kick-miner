import type { CoreLimitsType } from "../bindings/CoreLimitsType";
import { MilestoneAction } from "../bindings/MilestoneAction";
import type { MilestoneKind } from "../bindings/MilestoneKind";
import type { MilestoneType } from "../bindings/MilestoneType";
import type { ReachedMilestoneType } from "../bindings/ReachedMilestoneType";
import type { StreamerSettingsType } from "../bindings/StreamerSettingsType";
import type { StreamerViewType } from "../bindings/StreamerViewType";
import { t } from "../i18n/i18n.svelte";
import type { IconName } from "../icons.constants";
import { strong } from "../text.utils";
import { PLATFORM_MILESTONE_KINDS } from "../../platform/points";

// ! One value a platform lets a milestone follow: `written` is that value in a sentence.
export type MilestoneKindSpecType = {
  label: () => string;
  icon: IconName;
  max: (limits: CoreLimitsType) => number;
  current: (view: StreamerViewType) => number;
  written: (value: number, login: string | undefined) => string;
  title: (value: string) => string;
};

export enum MilestoneProblem {
  DUPLICATE = "DUPLICATE",
  NO_ACTION = "NO_ACTION",
}

export const MILESTONE_PROBLEM_TEXTS: Record<MilestoneProblem, () => string> = {
  [MilestoneProblem.DUPLICATE]: () => t.milestone_error_duplicate(),
  [MilestoneProblem.NO_ACTION]: () =>
    t.milestone_error_keep({
      action: strong(t.milestone_action_keep()),
      notify: strong(t.milestone_notify()),
    }),
};

// ! What a reached goal does to its channel, in the order the dialog offers them.
export const MILESTONE_ACTIONS: Record<
  MilestoneAction,
  { label: () => string; description: () => string }
> = {
  [MilestoneAction.STOP]: {
    label: () => t.milestone_action_stop(),
    description: () => t.milestone_action_stop_hint(),
  },
  [MilestoneAction.ALONE]: {
    label: () => t.milestone_action_alone(),
    description: () => t.milestone_action_alone_hint(),
  },
  [MilestoneAction.LAST]: {
    label: () => t.milestone_action_last(),
    description: () => t.milestone_action_last_hint(),
  },
  [MilestoneAction.KEEP]: {
    label: () => t.milestone_action_keep(),
    description: () => t.milestone_action_keep_hint(),
  },
};

export const MILESTONE_DEFAULT_ACTION = MilestoneAction.STOP;

// ! Read on use, not as the module loads: the platform's points module imports badges that lead
// back here, so its table is not there yet while this module loads.
export const milestoneKinds = (): MilestoneKind[] =>
  Object.keys(PLATFORM_MILESTONE_KINDS) as MilestoneKind[];

export const MILESTONE_DEFAULT_VALUE = 10_000;

export const milestoneMax = (kind: MilestoneKind, limits: CoreLimitsType): number =>
  PLATFORM_MILESTONE_KINDS[kind].max(limits);

type MilestoneKeyType = Pick<MilestoneType, "kind" | "value">;

// ! One string per milestone: a platform offering a single kind makes a kind comparison constant.
export const milestoneKey = (milestone: MilestoneKeyType): string =>
  `${milestone.kind}-${milestone.value}`;

const sameMilestone = (a: MilestoneKeyType, b: MilestoneKeyType): boolean =>
  milestoneKey(a) === milestoneKey(b);

// ! `replacing`: the milestone being edited, which the new values may keep.
export const milestoneProblem = (
  list: readonly MilestoneType[],
  candidate: MilestoneType,
  replacing: MilestoneType | null,
): MilestoneProblem | null => {
  if (candidate.action === MilestoneAction.KEEP && !candidate.notify) {
    return MilestoneProblem.NO_ACTION;
  }

  const others = replacing ? list.filter((item) => !sameMilestone(item, replacing)) : list;

  return others.some((item) => sameMilestone(item, candidate)) ? MilestoneProblem.DUPLICATE : null;
};

export const withMilestone = (
  list: readonly MilestoneType[],
  next: MilestoneType,
  replacing: MilestoneType | null,
): MilestoneType[] => {
  const index = replacing ? list.findIndex((item) => sameMilestone(item, replacing)) : -1;

  return index < 0 ? [...list, next] : list.map((item, at) => (at === index ? next : item));
};

export const withoutMilestone = (
  list: readonly MilestoneType[],
  gone: MilestoneType,
): MilestoneType[] => list.filter((item) => !sameMilestone(item, gone));

export const reachedOf = (
  view: StreamerViewType | undefined,
  milestone: MilestoneType,
): ReachedMilestoneType | undefined =>
  view?.milestones_reached.find((reached) => sameMilestone(reached, milestone));

// ! What a channel's reached goals do to it now, as the core reads them: the strongest action
// among them (the order of `MilestoneAction`), null while none is reached.
export const reachedAction = (
  streamer: StreamerSettingsType,
  view: StreamerViewType | undefined,
): MilestoneAction | null => {
  const order = Object.values(MilestoneAction);
  const places = streamer.milestones
    .filter((milestone) => reachedOf(view, milestone))
    .map((milestone) => order.indexOf(milestone.action));

  return places.length > 0 ? order[Math.min(...places)] : null;
};

// ! What the streamer stands at now, as the last read of its channel tells.
export const milestoneCurrent = (
  view: StreamerViewType | undefined,
  kind: MilestoneKind,
): number | null => (view ? PLATFORM_MILESTONE_KINDS[kind].current(view) : null);

export const milestoneValue = (
  kind: MilestoneKind,
  value: number,
  login: string | undefined,
): string => PLATFORM_MILESTONE_KINDS[kind].written(value, login);

export const milestoneTitle = (
  { kind, value }: MilestoneKeyType,
  login: string | undefined,
): string => PLATFORM_MILESTONE_KINDS[kind].title(milestoneValue(kind, value, login));
