import type { CategoryEntryType } from "../bindings/CategoryEntryType";
import type { CategoryType } from "../bindings/CategoryType";
import { categoryMarker, nameText, type TextCategoryType } from "../text.utils";
import { app } from "../state/app.svelte";
import { categoryUrl } from "./campaign.utils";
import { catalogue } from "./catalogue.svelte";

export type RunningCategoryType = { category: CategoryType; drops: number };

export const categoryEntryKey = (entry: CategoryEntryType): string => entry.id ?? entry.name;

const categoryName = (entry: CategoryEntryType): string => entry.name.trim().toLowerCase();

// ! Two accounts can hold one category differently: by id, or by name only (an entry saved before ids).
export const sameCategory = (a: CategoryEntryType, b: CategoryEntryType): boolean =>
  a.id && b.id ? a.id === b.id : categoryName(a) === categoryName(b);

// ! Categories asked « do you hold this one? » as `sameCategory` answers it, without a pass over
// the whole list per question.
export class CategorySet {
  readonly #ids = new Set<string>();
  readonly #names = new Set<string>();
  readonly #namesWithoutId = new Set<string>();

  constructor(entries: Iterable<CategoryEntryType> = []) {
    for (const entry of entries) {
      this.add(entry);
    }
  }

  add(entry: CategoryEntryType): void {
    const name = categoryName(entry);

    this.#names.add(name);

    if (entry.id) {
      this.#ids.add(entry.id);
    } else {
      this.#namesWithoutId.add(name);
    }
  }

  has(entry: CategoryEntryType): boolean {
    return entry.id
      ? this.#ids.has(entry.id) || this.#namesWithoutId.has(categoryName(entry))
      : this.#names.has(categoryName(entry));
  }
}

// ! Each entry keyed as its match in `reference`, so two lists that hold one category differently line up.
export const categoryKeysLike = (
  entries: CategoryEntryType[],
  reference: CategoryEntryType[],
): string[] =>
  entries.map((entry) =>
    categoryEntryKey(reference.find((other) => sameCategory(other, entry)) ?? entry),
  );

export const catalogueCategory = (name: string): CategoryType | undefined =>
  catalogue.campaigns.find((c) => c.category.name.toLowerCase() === name.toLowerCase())?.category;

// ! The image an account kept for a priority or excluded category from the
// search it was added through, shared across every account so a category
// without a running campaign still shows art once any account knows it.
const knownCategoryArt = (name: string): string | undefined => {
  const needle = name.toLowerCase();

  for (const account of app.snapshot?.accounts ?? []) {
    for (const entry of [
      ...account.settings.farm.priority_categories,
      ...account.settings.exclusions.categories.map((excluded) => excluded.category),
    ]) {
      if (entry.box_art_url && entry.name.toLowerCase() === needle) {
        return entry.box_art_url;
      }
    }
  }

  return undefined;
};

export const categoryArt = (name: string, art: string | undefined): string | undefined =>
  art ?? catalogueCategory(name)?.box_art_url ?? knownCategoryArt(name);

export const categoryPageUrl = (name: string, slug: string | undefined): string =>
  categoryUrl(name, slug ?? catalogueCategory(name)?.slug);

export const textCategory = (
  category: CategoryEntryType & { slug?: string },
): TextCategoryType => ({
  name: category.name,
  art: categoryArt(category.name, category.box_art_url),
  url: categoryPageUrl(category.name, category.slug),
});

// ! The parts of a detail line led by its category, which `textCategory(category)` fills as the line's
// only category: each a `Part` of a `DetailLine`, or joined in a line that never wraps (`categoryLine`).
export const categoryParts = (category: CategoryEntryType | null, rest: string[]): string[] => [
  ...(category ? [categoryMarker(0)] : []),
  ...rest.filter(Boolean).map(nameText),
];

export const categoryLine = (category: CategoryEntryType | null, rest: string[]): string =>
  categoryParts(category, rest).join(" · ");

export const lineCategories = (
  category: (CategoryEntryType & { slug?: string }) | null,
): TextCategoryType[] => (category ? [textCategory(category)] : []);

export const runningCategories = (now: number): RunningCategoryType[] => {
  const byName = new Map<string, RunningCategoryType>();

  for (const c of catalogue.campaigns) {
    if (new Date(c.ends_at).getTime() <= now) {
      continue;
    }

    const key = c.category.name.toLowerCase();
    const known = byName.get(key) ?? { category: c.category, drops: 0 };

    known.drops += c.drops.length;
    byName.set(key, known);
  }

  return [...byName.values()].sort((a, b) => a.category.name.localeCompare(b.category.name));
};
