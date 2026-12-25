import { IGNORED_OWN_SIDE, PLATFORM_EXCLUSION_SIDES } from "../../platform/exclusions";
import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { CategoryEntryType } from "../bindings/CategoryEntryType";
import type { ExclusionSide } from "../bindings/ExclusionSide";
import type { ExclusionSidesType } from "../bindings/ExclusionSidesType";
import type { ExclusionsType } from "../bindings/ExclusionsType";
import { IgnoredKind } from "../bindings/IgnoredKind";
import type { IgnoredEntryType } from "../bindings/IgnoredEntryType";
import { sameCategory } from "../catalogue/categories.utils";
import type { IconName } from "../icons.constants";
import type { ExcludedByType } from "../bindings/ExcludedByType";
import { ExclusionList } from "../bindings/ExclusionList";
import { t } from "../i18n/i18n.svelte";
import { strong } from "../text.utils";

export type ExclusionSideKey = keyof ExclusionSidesType;

// ! A side of the exclusions as the app declares it: the field it is, its name and icon, and the
// removal dialog's button that takes the entry off it.
export type ExclusionSideViewType = {
  side: ExclusionSide;
  key: ExclusionSideKey;
  icon: IconName;
  label: () => string;
  removeLabel: () => string;
};

const keyOf = (side: ExclusionSide): ExclusionSideKey | undefined =>
  PLATFORM_EXCLUSION_SIDES.find((view) => view.side === side)?.key;

export const EXCLUSION_SIDES: readonly ExclusionSide[] = PLATFORM_EXCLUSION_SIDES.map(
  (view) => view.side,
);

export const sidesWith = (on: readonly ExclusionSide[]): ExclusionSidesType =>
  Object.fromEntries(
    PLATFORM_EXCLUSION_SIDES.map((view) => [view.key, on.includes(view.side)]),
  ) as ExclusionSidesType;

export const covers = (sides: ExclusionSidesType, side: ExclusionSide): boolean => {
  const key = keyOf(side);

  return key !== undefined && sides[key];
};

export const liveSides = (sides: ExclusionSidesType): ExclusionSide[] =>
  EXCLUSION_SIDES.filter((side) => covers(sides, side));

export const anySide = (sides: ExclusionSidesType): boolean => liveSides(sides).length > 0;

export const setSide = (sides: ExclusionSidesType, side: ExclusionSide, on: boolean): void => {
  const key = keyOf(side);

  if (key !== undefined) {
    sides[key] = on;
  }
};

const mergeSides = (into: ExclusionSidesType, from: ExclusionSidesType): void => {
  for (const side of liveSides(from)) {
    setSide(into, side, true);
  }
};

export const EXCLUSION_LIST_LABELS: Record<ExclusionList, () => string> = {
  [ExclusionList.IGNORED]: () => t.exclusions_ignored_title(),
  [ExclusionList.CATEGORY]: () => t.exclusions_categories(),
  [ExclusionList.WORD]: () => t.exclusions_words(),
};

export const EXCLUSION_MODULES: Record<ExclusionList, string> = {
  [ExclusionList.IGNORED]: "ignored",
  [ExclusionList.CATEGORY]: "categories",
  [ExclusionList.WORD]: "words",
};

export const exclusionModule = (list: ExclusionList): string =>
  `[data-module="${EXCLUSION_MODULES[list]}"]`;

// ! « Why? » of a campaign an exclusion sets aside: which list, on which side.
export const excludedByHint = (by: ExcludedByType): string =>
  t.exclusions_hint_by({
    side: strong(PLATFORM_EXCLUSION_SIDES.find((view) => view.side === by.side)?.label() ?? ""),
    list: strong(EXCLUSION_LIST_LABELS[by.list]()),
  });

export const sameWord = (a: string, b: string): boolean =>
  a.trim().toLowerCase() === b.trim().toLowerCase();

// ! The Drops and badges ignored on their own side: never followed nor claimed
// (`Exclusions::ignored_drop_ids`).
export const ignoredRewardIds = (exclusions: ExclusionsType): string[] =>
  exclusions.ignored.flatMap((entry) => {
    const own = IGNORED_OWN_SIDE[entry.kind];

    return own !== undefined && covers(entry.sides, own) ? [entry.id] : [];
  });

export const ignoredCampaignEntry = (
  exclusions: ExclusionsType,
  campaignId: string,
): IgnoredEntryType | undefined =>
  exclusions.ignored.find(
    (entry) => entry.kind === IgnoredKind.CAMPAIGN && entry.id === campaignId,
  );

export const campaignIgnored = (exclusions: ExclusionsType, campaignId: string): boolean =>
  ignoredCampaignEntry(exclusions, campaignId) !== undefined;

export const ignoredCampaignIds = (exclusions: ExclusionsType): string[] =>
  exclusions.ignored.flatMap((entry) => (entry.kind === IgnoredKind.CAMPAIGN ? [entry.id] : []));

const coversAny = (sides: ExclusionSidesType, on: readonly ExclusionSide[]): boolean =>
  on.some((side) => covers(sides, side));

export const excludedCategories = (
  exclusions: ExclusionsType,
  sides: readonly ExclusionSide[],
): CategoryEntryType[] =>
  exclusions.categories.flatMap((entry) => (coversAny(entry.sides, sides) ? [entry.category] : []));

export const excludedWords = (
  exclusions: ExclusionsType,
  sides: readonly ExclusionSide[],
): string[] =>
  exclusions.words.flatMap((entry) => (coversAny(entry.sides, sides) ? [entry.word] : []));

// ! Each entry once (`Exclusions::add_*`): a duplicate only turns its sides on in the first.
export const addCategory = (
  exclusions: ExclusionsType,
  category: CategoryEntryType,
  sides: ExclusionSidesType,
): void => {
  const known = exclusions.categories.find((entry) => sameCategory(entry.category, category));

  if (known) {
    mergeSides(known.sides, sides);
  } else {
    exclusions.categories = [...exclusions.categories, { category, sides }];
  }
};

export const addWord = (
  exclusions: ExclusionsType,
  word: string,
  sides: ExclusionSidesType,
): void => {
  const trimmed = word.trim();
  const known = exclusions.words.find((entry) => sameWord(entry.word, trimmed));

  if (known) {
    mergeSides(known.sides, sides);
  } else if (trimmed !== "") {
    exclusions.words = [...exclusions.words, { word: trimmed, sides }];
  }
};

export const addIgnored = (exclusions: ExclusionsType, entry: IgnoredEntryType): void => {
  const known = exclusions.ignored.find((item) => item.kind === entry.kind && item.id === entry.id);

  if (known) {
    mergeSides(known.sides, entry.sides);
  } else {
    exclusions.ignored = [...exclusions.ignored, entry];
  }
};

export const removeIgnored = (exclusions: ExclusionsType, kind: IgnoredKind, id: string): void => {
  exclusions.ignored = exclusions.ignored.filter((entry) => entry.kind !== kind || entry.id !== id);
};

// ! Turning a side off: the entry goes once no side is left on.
export const withoutSides = <T extends { sides: ExclusionSidesType }>(
  list: T[],
  entry: T,
  off: readonly ExclusionSide[],
): T[] => {
  for (const side of off) {
    setSide(entry.sides, side, false);
  }

  return anySide(entry.sides) ? list : list.filter((item) => item !== entry);
};

// ! Some sides of a category on or off: added with those sides alone, gone once no side is left.
export const setCategorySides = (
  exclusions: ExclusionsType,
  category: CategoryEntryType,
  sides: readonly ExclusionSide[],
  on: boolean,
): void => {
  if (on) {
    addCategory(exclusions, category, sidesWith(sides));

    return;
  }

  const known = exclusions.categories.find((entry) => sameCategory(entry.category, category));

  if (known) {
    exclusions.categories = withoutSides(exclusions.categories, known, sides);
  }
};

export const setWordSides = (
  exclusions: ExclusionsType,
  word: string,
  sides: readonly ExclusionSide[],
  on: boolean,
): void => {
  if (on) {
    addWord(exclusions, word, sidesWith(sides));

    return;
  }

  const known = exclusions.words.find((entry) => sameWord(entry.word, word));

  if (known) {
    exclusions.words = withoutSides(exclusions.words, known, sides);
  }
};

export const categoryExcludedOn = (
  settings: AccountSettingsType,
  category: CategoryEntryType,
  side: ExclusionSide,
): boolean =>
  settings.exclusions.categories.some(
    (entry) => sameCategory(entry.category, category) && covers(entry.sides, side),
  );
