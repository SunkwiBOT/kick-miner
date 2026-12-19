import type { IconName } from "../icons.constants";
import { siteHost, siteUrl } from "../site-account/site.utils";
import {
  BRANDS,
  BrandLook,
  type BrandType,
  CONTROL_SERVICES,
  EXTENSION_PATH,
  SITE_HOSTS,
} from "./brands.constants";

export enum BrandTermKind {
  BRAND = "BRAND",
  ADDRESS = "ADDRESS",
  EXTENSION = "EXTENSION",
}

export type BrandTermType =
  | { kind: BrandTermKind.BRAND; brand: BrandType; text: string }
  | { kind: BrandTermKind.ADDRESS | BrandTermKind.EXTENSION; url: string; text: string };

const escapeRegExp = (value: string): string => value.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

// ! Longest first, so a longer name is never cut by a shorter one inside it.
const alternation = (names: Map<string, BrandType>): string =>
  [...names.keys()]
    .sort((left, right) => right.length - left.length)
    .map(escapeRegExp)
    .join("|");

const BRANDS_BY_NAME = new Map(BRANDS.map((brand) => [brand.name, brand]));
const NAMES = alternation(BRANDS_BY_NAME);
const CONTROL_BRANDS = new Map(
  [...BRANDS, ...CONTROL_SERVICES].map((brand) => [brand.name, brand]),
);
const CONTROL_NAMES = new RegExp(
  `(?<![\\p{L}\\p{N}])(${alternation(CONTROL_BRANDS)})(?![\\p{L}\\p{N}])`,
  "gu",
);

// ! An address never takes a sentence's closing punctuation; a name stands as a whole word.
const ADDRESS_PATH = "(?:/[\\p{L}\\p{N}\\-._~/?=&#%]*[\\p{L}\\p{N}/_\\-])?";

// ! The site the app talks to may be a test site on this machine (`siteHost()`): its address is one too.
const patterns = new Map<string, RegExp>();

const patternFor = (host: string): RegExp => {
  const known = patterns.get(host);

  if (known) {
    return known;
  }

  const hosts = SITE_HOSTS.includes(host) ? SITE_HOSTS : [...SITE_HOSTS, host];
  const pattern = new RegExp(
    `(?<![\\p{L}\\p{N}@.\\-/])((?:https?://)?(?:${hosts.map(escapeRegExp).join("|")})${ADDRESS_PATH})|(?<![\\p{L}\\p{N}])(${NAMES})(?![\\p{L}\\p{N}])`,
    "gu",
  );

  patterns.set(host, pattern);

  return pattern;
};

const addressUrl = (address: string): string => {
  if (/^https?:\/\//u.test(address)) {
    return address;
  }

  const site = new URL(siteUrl());

  return address.split("/")[0] === site.host
    ? `${site.protocol}//${address}`
    : `https://${address}`;
};

// ! Splits a run of text around our brands and our sites' addresses, for `RichText` to draw.
export const brandTerms = (text: string): (string | BrandTermType)[] => {
  const pieces: (string | BrandTermType)[] = [];
  let last = 0;

  for (const match of text.matchAll(patternFor(siteHost()))) {
    const [term, address, name] = match;

    pieces.push(text.slice(last, match.index));
    pieces.push(
      address
        ? { kind: BrandTermKind.ADDRESS, url: addressUrl(address), text: term }
        : {
            kind: BrandTermKind.BRAND,
            brand: BRANDS_BY_NAME.get(name) as BrandType,
            text: term,
          },
    );
    last = match.index + term.length;
  }

  pieces.push(text.slice(last));

  return pieces;
};

// ! Splits a control's label around the brands and services it names, each drawn with its logo.
export const controlTerms = (text: string): (string | BrandTermType)[] => {
  const pieces: (string | BrandTermType)[] = [];
  let last = 0;

  for (const match of text.matchAll(CONTROL_NAMES)) {
    const [term] = match;

    pieces.push(text.slice(last, match.index));
    pieces.push({
      kind: BrandTermKind.BRAND,
      brand: CONTROL_BRANDS.get(term) as BrandType,
      text: term,
    });
    last = match.index + term.length;
  }

  pieces.push(text.slice(last));

  return pieces;
};

// ! One logo per control: which of the brands its label names (`undefined` for any other part)
// show their logo, the first of each logo only, none for the one its `lead` icon already is.
export const shownLogos = (
  brands: readonly (BrandType | undefined)[],
  lead: IconName | undefined,
): boolean[] => {
  const shown = new Set<string>(lead ? [lead] : []);

  return brands.map((brand) => {
    const logo = brand?.logo;
    const key = logo && (logo.look === BrandLook.SERVICE ? logo.icon : logo.src);

    if (!key || shown.has(key)) {
      return false;
    }

    shown.add(key);

    return true;
  });
};

// ! « The extension » a translation wraps (`EXTENSION_MARK`): our extension's page on the site.
export const extensionTerm = (text: string): BrandTermType => ({
  kind: BrandTermKind.EXTENSION,
  url: `${siteUrl()}${EXTENSION_PATH}`,
  text,
});
