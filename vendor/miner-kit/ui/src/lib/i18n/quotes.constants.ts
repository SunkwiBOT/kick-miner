import type { ResolvedLanguageType } from "./i18n.constants";

// ! Each language's quotation marks, as its translations write them; French sets them off with a
// narrow no-break space (U+202F). Plain keys, no enum: the checks import this file as is.
export const QUOTE_MARKS: Record<ResolvedLanguageType, readonly [string, string]> = {
  bg: ["„", "“"],
  cs: ["„", "“"],
  da: ["»", "«"],
  de: ["„", "“"],
  el: ["«", "»"],
  en: ["“", "”"],
  "es-419": ['"', '"'],
  "es-ES": ["«", "»"],
  fi: ["”", "”"],
  fr: ["«", "»"],
  hu: ["„", "”"],
  id: ['"', '"'],
  it: ["«", "»"],
  ja: ["「", "」"],
  ko: ['"', '"'],
  nb: ["«", "»"],
  nl: ['"', '"'],
  pl: ["„", "”"],
  "pt-BR": ["“", "”"],
  "pt-PT": ["«", "»"],
  ro: ["„", "”"],
  ru: ["«", "»"],
  sv: ["”", "”"],
  th: ['"', '"'],
  tr: ["“", "”"],
  uk: ["«", "»"],
  vi: ['"', '"'],
  "zh-CN": ["“", "”"],
  "zh-TW": ["「", "」"],
};

export const QUOTE_PADDING: Partial<Record<ResolvedLanguageType, string>> = { fr: "\u202f" };
