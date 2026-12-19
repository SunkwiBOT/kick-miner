// ! A picture-less avatar takes a colour of its own, the same for a name on every screen: on
// the muted surface of the panels around it, a lone letter would not read as an avatar.
const HUES = 360;

export const avatarHue = (name: string): number => {
  let hash = 0;

  for (const character of name.toLowerCase()) {
    hash = (hash * 31 + (character.codePointAt(0) ?? 0)) % HUES;
  }

  return hash;
};

const WORD_START = /[\p{L}\p{N}]/u;
const INITIALS_MAX = 2;

// ! The first letter or digit of its first two words, emojis and symbols skipped, as the sites
// write a picture-less name.
export const initialsOf = (name: string): string =>
  name
    .split(/\s+/)
    .map((word) => Array.from(word).find((character) => WORD_START.test(character)))
    .filter((letter) => letter !== undefined)
    .slice(0, INITIALS_MAX)
    .join("")
    .toLocaleUpperCase();

// ! Dark enough for its white letter to read on it, in either theme.
export const avatarBackground = (name: string): string => `oklch(0.5 0.12 ${avatarHue(name)})`;
