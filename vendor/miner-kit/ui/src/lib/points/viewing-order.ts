import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { PointsRule } from "../bindings/PointsRule";
import { orderSentence } from "../format.utils";
import { type LabelledPointsReasonType, POINTS_REASONS } from "./points-reasons";
import { moveLike, placeOf } from "../accounts/changes.utils";
import { saveSwitch } from "../accounts/farm-edits";
import { changeAccounts, ruleMoved } from "../state/bulk.svelte";
import { PLATFORM_POINTS_RULES } from "../../platform/points";

type PointsToggleType = {
  on: (settings: AccountSettingsType) => boolean;
  set: (settings: AccountSettingsType, on: boolean) => void;
};

// ! A rule of the viewing order or a fallback after it, as the app declares it: the reasons its
// channels are watched for, its own setting's name and description when it is one, and the live
// channels it takes.
export type PointsRuleViewType = {
  reasons: LabelledPointsReasonType[];
  title: (() => string) | null;
  text: () => string;
  // ! Its channels in the order's one-line summary; none for a rule that ranks no channel first.
  summary: (() => string) | null;
  // ! More on the rule behind an « i » beside its title, and an exception to it under its text.
  info?: () => string;
  note?: () => string;
  toggle: PointsToggleType | null;
  takes: (account: AccountSnapshotType, login: string) => boolean;
};

export type PointsOptionViewType = {
  key: string;
  title: () => string;
  text: () => string;
  toggle: PointsToggleType;
};

export type PointsFallbackViewType = Omit<PointsRuleViewType, "summary"> & {
  options: { text: () => string; switches: PointsOptionViewType[] } | null;
};

// ! The app's own support channel, on its own card under the viewing order's rules: watched only
// when nothing else is live while it is last of the list, else a line telling its place in it.
export type PointsSupportViewType = {
  // ! Its card's title and the gold rule above it.
  title: () => string;
  text: () => string;
  // ! While the user's own goal ranks it with the list instead (`lifted`).
  goalText?: () => string;
  switchLabel: () => string;
  placeText: (place: number) => string;
  // ! Last of the list, yet ranked by the rules above for now.
  lifted?: (account: AccountSnapshotType, login: string) => boolean;
};

// ! A rule is named by its setting when it is one, else by the reason its channels are watched for.
export const ruleName = (view: Pick<PointsRuleViewType, "title" | "reasons">): string =>
  view.title?.() ?? POINTS_REASONS[view.reasons[0]].label();

// ! The rules that are on, down to the list's own order, which takes every channel left.
export const viewingSummary = (settings: AccountSettingsType): string => {
  const order = settings.channel_points.rule_order;
  const rules = order
    .slice(0, order.indexOf(PointsRule.LIST_ORDER) + 1)
    .map((rule) => PLATFORM_POINTS_RULES[rule])
    .filter((view) => view.toggle?.on(settings) ?? true);

  return orderSentence(rules.flatMap((view) => view.summary?.() ?? []));
};

// ! The order and each switch save at once, with their toast and « Apply to other accounts ».
export const moveRule = (
  account: AccountSnapshotType,
  order: PointsRule[],
  moved: PointsRule,
): Promise<void> => {
  const place = placeOf(order, moved);
  const said = ruleMoved(ruleName(PLATFORM_POINTS_RULES[moved]), place.index);

  return changeAccounts([account.id], said, (settings) => {
    const next = moveLike(settings.channel_points.rule_order, moved, place);

    if (next) {
      const order = settings.channel_points.rule_order;

      settings.channel_points.rule_order = next.flatMap((key) =>
        order.filter((rule) => rule === key),
      );
    }
  });
};

export const switchRule = (
  account: AccountSnapshotType,
  view: Omit<PointsRuleViewType, "summary">,
  on: boolean,
): Promise<void> =>
  view.toggle && view.title
    ? saveSwitch(account, view.title(), on, (settings) => view.toggle?.set(settings, on))
    : Promise.resolve();

export const switchOption = (
  account: AccountSnapshotType,
  option: PointsOptionViewType,
  on: boolean,
): Promise<void> =>
  saveSwitch(account, option.title(), on, (settings) => option.toggle.set(settings, on));
