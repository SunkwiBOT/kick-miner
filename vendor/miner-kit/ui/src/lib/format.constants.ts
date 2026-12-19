// ! Languages whose grammar capitalises every noun: a list item inside a sentence keeps its capital.
export const NOUN_CAPITAL_LANGUAGES: Readonly<Record<string, true>> = { de: true };

export enum BoxArtSize {
  CARD = "285x380",
  ACTIVITY = "144x192",
  ROW = "120x160",
}

export enum DurationUnit {
  MILLISECOND = "millisecond",
  SECOND = "second",
  MINUTE = "minute",
  HOUR = "hour",
  DAY = "day",
}

// ! Decimal units, smallest first: a size is told in the largest one it reaches.
export const BYTE_UNITS: readonly { unit: string; bytes: number }[] = [
  { unit: "byte", bytes: 1 },
  { unit: "kilobyte", bytes: 1_000 },
  { unit: "megabyte", bytes: 1_000_000 },
  { unit: "gigabyte", bytes: 1_000_000_000 },
];
