// ! The lines the user edited, by event: the settings keep these only.

export const withoutTemplate = (
  templates: Record<string, string>,
  key: string,
): Record<string, string> =>
  Object.fromEntries(Object.entries(templates).filter(([event]) => event !== key));

// ! Only an edited line is kept: one typed back to its default is the default again, so it keeps
// following the notifications' language.
export const withTemplate = (
  templates: Record<string, string>,
  key: string,
  text: string,
  fallback: string,
): Record<string, string> => {
  const others = withoutTemplate(templates, key);

  return text === fallback ? others : { ...others, [key]: text };
};
