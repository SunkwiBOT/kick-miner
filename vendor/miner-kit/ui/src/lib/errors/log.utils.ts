// ! What the console keeps of an error: its name and message, never the object itself, which may
// carry a request's headers or a response's body.
const errorText = (error: unknown): string => {
  if (error instanceof Error) {
    return `${error.name}: ${error.message}`;
  }

  return typeof error === "string" ? error : Object.prototype.toString.call(error);
};

export const logWarning = (context: string, error: unknown): void => {
  console.warn(`${context}: ${errorText(error)}`);
};

export const logError = (context: string, error: unknown): void => {
  console.error(`${context}: ${errorText(error)}`);
};
