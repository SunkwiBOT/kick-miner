export const remember = (key: string, value: string): void => {
  try {
    localStorage.setItem(key, value);
  } catch (e: unknown) {
    // ! Storage can be off (private window); what it keeps is only a convenience.
  }
};

export const recall = (key: string): string | null => {
  try {
    return localStorage.getItem(key);
  } catch (e: unknown) {
    return null;
  }
};

const isObject = (value: unknown): value is object =>
  typeof value === "object" && value !== null && !Array.isArray(value);

// ! One small JSON object under one storage key, a value per page or account; a value that no
// longer reads as expected (an older shape, a hand edit) is left out rather than trusted.
export const recallEntry = <T>(
  key: string,
  entry: string,
  isValue: (value: unknown) => value is T,
): T | undefined => {
  let parsed: unknown;

  try {
    parsed = JSON.parse(recall(key) ?? "{}");
  } catch (e: unknown) {
    return undefined;
  }

  if (!isObject(parsed)) {
    return undefined;
  }

  const value: unknown = Reflect.get(parsed, entry);

  return isValue(value) ? value : undefined;
};

export const rememberEntry = (key: string, entry: string, value: unknown): void => {
  let parsed: unknown;

  try {
    parsed = JSON.parse(recall(key) ?? "{}");
  } catch (e: unknown) {
    parsed = {};
  }

  remember(key, JSON.stringify({ ...(isObject(parsed) ? parsed : {}), [entry]: value }));
};
