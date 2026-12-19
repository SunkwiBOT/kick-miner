import { PLATFORM_EXCLUSION_SIDES } from "../../platform/exclusions";
import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { CategoryEntryType } from "../bindings/CategoryEntryType";
import type { ExclusionSide } from "../bindings/ExclusionSide";
import type { ExclusionSidesType } from "../bindings/ExclusionSidesType";
import type { ExclusionsType } from "../bindings/ExclusionsType";
import { ExclusionList } from "../bindings/ExclusionList";
import type { IgnoredEntryType } from "../bindings/IgnoredEntryType";
import { sameCategory, textCategory } from "../catalogue/categories.utils";
import { listAll } from "../format.utils";
import { ChangeKind } from "../state/state.constants";
import { changeAccounts, exclusionChange } from "../state/bulk.svelte";
import { strong, type TextCategoryType } from "../text.utils";
import { EXCLUSION_SIDES, liveSides, sameWord, setSide, sidesWith } from "./exclusions.utils";

// ! One entry of the three lists, whichever list holds it: what finds it again on any account.
export type ExclusionRefType =
  | { list: ExclusionList.CATEGORY; category: CategoryEntryType }
  | { list: ExclusionList.WORD; word: string }
  | { list: ExclusionList.IGNORED; entry: IgnoredEntryType };

type HeldType = { sides: ExclusionSidesType };

const held = (exclusions: ExclusionsType, ref: ExclusionRefType): HeldType | undefined => {
  switch (ref.list) {
    case ExclusionList.CATEGORY:
      return exclusions.categories.find((entry) => sameCategory(entry.category, ref.category));
    case ExclusionList.WORD:
      return exclusions.words.find((entry) => sameWord(entry.word, ref.word));
    case ExclusionList.IGNORED:
      return exclusions.ignored.find(
        (entry) => entry.kind === ref.entry.kind && entry.id === ref.entry.id,
      );
  }
};

const insert = (
  exclusions: ExclusionsType,
  ref: ExclusionRefType,
  sides: ExclusionSidesType,
): void => {
  switch (ref.list) {
    case ExclusionList.CATEGORY:
      exclusions.categories = [{ category: ref.category, sides }, ...exclusions.categories];
      break;
    case ExclusionList.WORD:
      exclusions.words = [{ word: ref.word.trim(), sides }, ...exclusions.words];
      break;
    case ExclusionList.IGNORED:
      exclusions.ignored = [{ ...ref.entry, sides }, ...exclusions.ignored];
      break;
  }
};

const drop = (exclusions: ExclusionsType, ref: ExclusionRefType): void => {
  const entry = held(exclusions, ref);

  exclusions.categories = exclusions.categories.filter((item) => item !== entry);
  exclusions.words = exclusions.words.filter((item) => item !== entry);
  exclusions.ignored = exclusions.ignored.filter((item) => item !== entry);
};

// ! Turns some sides on or off: an entry missing is added with them, one left with no side goes
// (the dialog asks first, on the page that shows it).
export const setSidesIn = (
  exclusions: ExclusionsType,
  ref: ExclusionRefType,
  sides: readonly ExclusionSide[],
  on: boolean,
): void => {
  const entry = held(exclusions, ref);

  if (!entry) {
    if (on) {
      insert(exclusions, ref, sidesWith(sides));
    }

    return;
  }

  for (const side of sides) {
    setSide(entry.sides, side, on);
  }

  if (liveSides(entry.sides).length === 0) {
    drop(exclusions, ref);
  }
};

export const sidesText = (sides: readonly ExclusionSide[]): string =>
  listAll(
    PLATFORM_EXCLUSION_SIDES.filter((view) => sides.includes(view.side)).map((view) =>
      strong(view.label()),
    ),
  );

const subjectOf = (
  ref: ExclusionRefType,
  name: string,
): { name: string; categories?: TextCategoryType[] } =>
  ref.list === ExclusionList.CATEGORY
    ? { name, categories: [textCategory(ref.category)] }
    : { name: ref.list === ExclusionList.WORD ? `"${name}"` : name };

const sidesAfter = (
  exclusions: ExclusionsType,
  ref: ExclusionRefType,
  sides: readonly ExclusionSide[],
  on: boolean,
): ExclusionSide[] => {
  const entry = held(exclusions, ref);
  const live = entry ? liveSides(entry.sides) : [];

  return on
    ? EXCLUSION_SIDES.filter((side) => live.includes(side) || sides.includes(side))
    : live.filter((side) => !sides.includes(side));
};

// ! Saved at once: the exclusion lists are shared by several pages and save like a draggable list.
export const editExclusion = (
  account: AccountSnapshotType,
  ref: ExclusionRefType,
  name: string,
  sides: readonly ExclusionSide[],
  on: boolean,
): Promise<void> => {
  const before = held(account.settings.exclusions, ref);
  const after = sidesAfter(account.settings.exclusions, ref, sides, on);
  const kind =
    after.length === 0
      ? ChangeKind.EXCLUSION_REMOVED
      : before
        ? ChangeKind.EXCLUSION_CHANGED
        : ChangeKind.EXCLUSION_ADDED;
  const apply = (settings: AccountSettingsType): void =>
    setSidesIn(settings.exclusions, ref, sides, on);

  return changeAccounts(
    [account.id],
    exclusionChange(kind, subjectOf(ref, name), sidesText(after)),
    apply,
  );
};
