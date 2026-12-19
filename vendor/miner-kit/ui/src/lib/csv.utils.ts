// ! Exports open as-is in a spreadsheet, as the core's own: UTF-8 BOM, CRLF endings, RFC 4180
// quoting, and a value starting with a formula prefix quoted behind a `'` guard
// (https://owasp.org/www-community/attacks/CSV_Injection), also behind leading
// spaces, which a spreadsheet may trim on import.
const CSV_BOM = "\uFEFF";
const FORMULA_START = /^(?:[\t\r]|\s*[=+\-@])/;
const NEEDS_QUOTES = /[",\r\n]/;

const csvField = (value: string): string => {
  const guarded = FORMULA_START.test(value);

  return guarded || NEEDS_QUOTES.test(value)
    ? `"${guarded ? "'" : ""}${value.replaceAll('"', '""')}"`
    : value;
};

export const csvText = (rows: readonly (readonly string[])[]): string =>
  `${CSV_BOM}${rows.map((row) => row.map(csvField).join(",")).join("\r\n")}\r\n`;
