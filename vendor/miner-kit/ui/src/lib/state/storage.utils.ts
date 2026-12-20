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

export const forget = (key: string): void => {
  try {
    localStorage.removeItem(key);
  } catch (e: unknown) {
    // ! Storage can be off (private window): nothing was kept there either.
  }
};
