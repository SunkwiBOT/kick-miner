export const keepFormats = <O extends object, F>(create: (locale: string, options: O) => F) => {
  const known = new Map<string, F>();

  return (locale: string, options: O): F => {
    const key = `${locale} ${JSON.stringify(options)}`;
    const cached = known.get(key);

    if (cached) {
      return cached;
    }

    const format = create(locale, options);

    known.set(key, format);

    return format;
  };
};

export const numberFormat = keepFormats(
  (locale, options: Intl.NumberFormatOptions) => new Intl.NumberFormat(locale, options),
);

export const listFormat = keepFormats(
  (locale, options: Intl.ListFormatOptions) => new Intl.ListFormat(locale, options),
);
