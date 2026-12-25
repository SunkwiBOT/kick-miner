import { BRANDS } from "./brands/brands.constants";
import { locale, t } from "./i18n/i18n.svelte";
import {
  BYTE_UNITS,
  type BoxArtSize,
  DurationUnit,
  NOUN_CAPITAL_LANGUAGES,
} from "./format.constants";
import { listFormat, numberFormat } from "./intl.utils";
import { span } from "./time/span.utils";
import { HOUR_MS, MINUTE_MS, SECOND_MS } from "./time/time.constants";
import { type LiveTextType, personMarker, pointsText, strong } from "./text.utils";

export const number = (value: number): string => numberFormat(locale.current, {}).format(value);

// ! An amount of channel points in a sentence: `login`, the channel they are on when it is one.
export const points = (amount: number, login?: string): string => pointsText(number(amount), login);

export const liveCount = (
  count: number,
  digits: number,
  sentence: (count: string) => string,
  written: (count: number) => string = (value) => strong(number(value)),
): LiveTextType => ({
  text: sentence(written(count)),
  widest: [sentence(written(10 ** Math.max(digits, String(Math.trunc(count)).length) - 1))],
});

const NUMBER_PARTS = new Set<Intl.NumberFormatPartTypes>([
  "integer",
  "group",
  "decimal",
  "fraction",
]);

// ! A size as rich text, its number in bold as every count: « **5,2** Mo ».
export const byteSize = (bytes: number): string => {
  const { unit, bytes: step } =
    BYTE_UNITS.findLast((entry) => bytes >= entry.bytes) ?? BYTE_UNITS[0];
  const parts = numberFormat(locale.current, {
    style: "unit",
    unit,
    unitDisplay: "short",
    maximumFractionDigits: 1,
  }).formatToParts(bytes / step);
  let text = "";
  let digits = "";

  for (const part of parts) {
    if (NUMBER_PARTS.has(part.type)) {
      digits += part.value;
    } else {
      text += (digits && strong(digits)) + part.value;
      digits = "";
    }
  }

  return text + (digits && strong(digits));
};

export const percent = (current: number, required: number): number =>
  required <= 0 ? 0 : Math.min(100, Math.round((current / required) * 100));

const unit = (value: number, name: DurationUnit): string =>
  numberFormat(locale.current, {
    style: "unit",
    unit: name,
    unitDisplay: "short",
  }).format(value);

export const minutes = (count: number): string =>
  numberFormat(locale.current, {
    style: "unit",
    unit: DurationUnit.MINUTE,
    unitDisplay: "long",
  }).format(count);

export const longDuration = (count: number): string =>
  count % 60 === 0
    ? numberFormat(locale.current, {
        style: "unit",
        unit: DurationUnit.HOUR,
        unitDisplay: "long",
      }).format(count / 60)
    : minutes(count);

export const listAll = (items: string[]): string =>
  listFormat(locale.current, { type: "conjunction" }).format(items);

const ACRONYM_START = /^\p{Lu}{2,}(?!\p{Ll})/u;

// ! Labels inside a sentence: every item after the first in lowercase
// (« The app's password, remote access, proxy and Local API. »), except in a language
// that capitalises every noun, an item opening on an acronym (« API locale ») and a brand.
const sentenceItems = (items: string[]): string[] => {
  const keepsCapitals = locale.current.split("-")[0] in NOUN_CAPITAL_LANGUAGES;

  return items.map((item, index) =>
    index === 0 ||
    keepsCapitals ||
    ACRONYM_START.test(item) ||
    BRANDS.some((brand) => item.startsWith(brand.name))
      ? item
      : item.charAt(0).toLocaleLowerCase(locale.current) + item.slice(1),
  );
};

export const sentenceList = (items: string[]): string => listAll(sentenceItems(items));

// ! Labels in the order they come (« Watch streaks, subscriptions, then your list. »), split by the
// language's own comma: what stands between the first two items of a longer list.
export const orderSentence = (labels: string[]): string => {
  const items = sentenceItems(labels);
  const last = items.pop() ?? "";
  const comma = listFormat(locale.current, { type: "conjunction" }).formatToParts([
    "1",
    "2",
    "3",
  ])[1].value;

  return items.length === 0 ? last : t.order_summary({ items: items.join(comma), last });
};

// ! The persons `from`…`from + count - 1` of a sentence, joined as a list ("A, B and C").
export const peopleMarkers = (from: number, count: number): string =>
  listAll(Array.from({ length: count }, (_, index) => personMarker(from + index)));

export const list = (items: string[]): string =>
  listFormat(locale.current, { type: "disjunction" }).format(items);

export const formatPercent = (value: number): string =>
  numberFormat(locale.current, { style: "percent", maximumFractionDigits: 0 }).format(value / 100);

// ! A short duration and the count it leads with, which picks a sentence's plural around it.
const shortSpan = (ms: number): { text: string; count: number } => {
  const { minutes, hours, days } = span(Math.max(0, ms));

  if (minutes < 60) {
    return { text: unit(minutes, DurationUnit.MINUTE), count: minutes };
  }

  if (hours < 48) {
    return {
      text:
        minutes % 60
          ? `${unit(hours, DurationUnit.HOUR)} ${unit(minutes % 60, DurationUnit.MINUTE)}`
          : unit(hours, DurationUnit.HOUR),
      count: hours,
    };
  }

  return { text: unit(days, DurationUnit.DAY), count: days };
};

export const shortDuration = (ms: number): string => shortSpan(ms).text;

export const shortDurationCount = (ms: number): number => shortSpan(ms).count;

export const elapsed = (ms: number): string => {
  if (ms < SECOND_MS) {
    return unit(ms, DurationUnit.MILLISECOND);
  }

  if (ms >= MINUTE_MS) {
    return shortDuration(ms);
  }

  return numberFormat(locale.current, {
    style: "unit",
    unit: DurationUnit.SECOND,
    unitDisplay: "short",
    maximumFractionDigits: 1,
  }).format(ms / SECOND_MS);
};

export const boxArt = (url: string | undefined, size: BoxArtSize): string | null =>
  url ? url.replace(/-\d+x\d+(\.\w+)$/, `-${size}$1`) : null;

export const maskId = (id: string): string =>
  id.length <= 6 ? id : `${id.slice(0, 4)}…${id.slice(-3)}`;

export const mmss = (ms: number): string => {
  const total = Math.max(0, Math.round(ms / 1000));

  return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, "0")}`;
};

// ! A time left: minutes:seconds under an hour, past it a short duration ("2 h 5 min"), never
// thousands of minutes.
export const countdown = (ms: number): string => (ms < HOUR_MS ? mmss(ms) : shortDuration(ms));
