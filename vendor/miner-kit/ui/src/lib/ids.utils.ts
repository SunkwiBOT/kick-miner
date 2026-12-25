// ! Not `crypto.randomUUID()`: it needs a secure context, and a dashboard on the local network is plain HTTP.
export const randomId = (): string =>
  Array.from(crypto.getRandomValues(new Uint8Array(16)), (byte) =>
    byte.toString(16).padStart(2, "0"),
  ).join("");
