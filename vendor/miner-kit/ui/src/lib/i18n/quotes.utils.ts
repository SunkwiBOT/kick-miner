import type { ResolvedLanguageType } from "./i18n.constants";
import { QUOTE_MARKS, QUOTE_PADDING } from "./quotes.constants";

const STRAIGHT_PAIR = /"\s*([^"]*?\S)\s*"/g;

// ! A straight pair inside a name the platform gives (a Drop called "Miga" Title) reads with the
// language's own marks; the data itself stays as the platform wrote it.
export const localQuotes = (text: string, language: ResolvedLanguageType): string => {
  if (!text.includes('"')) {
    return text;
  }

  const [open, close] = QUOTE_MARKS[language];
  const padding = QUOTE_PADDING[language] ?? "";

  return text.replace(
    STRAIGHT_PAIR,
    (_, inner: string) => `${open}${padding}${inner}${padding}${close}`,
  );
};
