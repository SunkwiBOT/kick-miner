import { uniqueBy } from "../compare.utils";

// ! The live channels lead, the listed ones not live follow: a login live and listed, or listed
// twice, shows once.
export const liveFirst = <T>(
  live: readonly T[],
  listed: readonly T[],
  login: (item: T) => string,
): T[] => uniqueBy([...live, ...listed], login);
