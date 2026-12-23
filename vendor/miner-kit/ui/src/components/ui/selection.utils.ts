import { locale, t } from "../../lib/i18n/i18n.svelte";
import { number } from "../../lib/format.utils";
import { type LiveTextType, strong } from "../../lib/text.utils";

export const selectedCount = (selected: number, total: number): LiveTextType => {
  const sentence = (count: number): string =>
    t.common_selected_count({ selectedCount: strong(number(count)), total: strong(number(total)) });

  return { text: sentence(selected), widest: [sentence(total)] };
};

// ! The largest count up to `total` of each plural form the language has: the longest a sentence
// gets in that form.
const largestOfEachForm = (total: number): number[] => {
  const rules = new Intl.PluralRules(locale.current);
  const forms = new Map<Intl.LDMLPluralRule, number>();
  const all = rules.resolvedOptions().pluralCategories.length;

  for (let count = total; count > 0 && forms.size < all; count -= 1) {
    const form = rules.select(count);

    if (!forms.has(form)) {
      forms.set(form, count);
    }
  }

  return [...forms.values()];
};

// ! What a selection bar says is ticked, with the room of the longest it can say: the buttons
// after it never move as boxes are ticked.
export const liveSelection = (
  chosen: number,
  total: number,
  none: string,
  sentence: (count: number) => string,
): LiveTextType => ({
  text: chosen === 0 ? none : sentence(chosen),
  widest: [...new Set([none, ...largestOfEachForm(total).map(sentence)])],
});
