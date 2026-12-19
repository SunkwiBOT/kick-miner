// ! Compared as JSON: both values must list their keys in the same order, as copies of one shape do.
export const sameValue = (a: unknown, b: unknown): boolean =>
  JSON.stringify(a) === JSON.stringify(b);

// ! The first item of each key stays, in order: a keyed list never meets one key twice.
export const uniqueBy = <T>(items: readonly T[], key: (item: T) => string): T[] => {
  const seen = new Set<string>();

  return items.filter((item) => {
    const id = key(item);

    if (seen.has(id)) {
      return false;
    }

    seen.add(id);

    return true;
  });
};
