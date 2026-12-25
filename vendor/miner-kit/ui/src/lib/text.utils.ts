import { accountName } from "./accounts/account-name";
import type { AccountSnapshotType } from "./bindings/AccountSnapshotType";
import type { BrandTermType } from "./brands/brand-terms.utils";
import type { PictureKind } from "../components/ui/picture.constants";
import { QUOTE_MARKS } from "./i18n/quotes.constants";

export type LinkTargetType = { url: string } | { open: () => void };

export type LiveTextType = { text: string; widest: string[] };

// ! A picture shown inside a link, before its label (a campaign's own image, a reward's).
// `color`: a channel's own reward, whose default picture is white and only reads on the channel's colour.
export type TextPictureType = { url: string | undefined; kind: PictureKind; color?: string };

export type TextLinkType = LinkTargetType & {
  label: string;
  picture?: TextPictureType;
  // ! The label is a control's own: a brand it names shows its logo, as on that control.
  control?: boolean;
};

const LINK_DELIMITER = "\uE000";

export const linkMarker = (index: number): string => `${LINK_DELIMITER}${index}${LINK_DELIMITER}`;

export type TextPersonType = {
  name: string;
  avatar: string | undefined;
  channel: string | null;
};

const PERSON_DELIMITER = "\uE001";

export const accountPerson = (account: AccountSnapshotType): TextPersonType => ({
  name: accountName(account),
  avatar: account.avatar_url,
  channel: null,
});

export const personMarker = (index: number): string =>
  `${PERSON_DELIMITER}${index}${PERSON_DELIMITER}`;

const CODE_DELIMITER = "\uE002";

// ! `kind`: another picture than a game's box art, such as a badge's.
export type TextCategoryType = {
  name: string;
  art: string | undefined;
  url: string | null;
  kind?: PictureKind;
  color?: string;
};

const CATEGORY_DELIMITER = "\uE003";

export const categoryMarker = (index: number): string =>
  `${CATEGORY_DELIMITER}${index}${CATEGORY_DELIMITER}`;

// ! A name that opens nothing, its picture beside it as in a link; bold alone without one.
export const picturedName = (
  name: string,
  picture: TextPictureType | undefined,
  categories: TextCategoryType[],
): string =>
  picture
    ? categoryMarker(
        categories.push({
          name,
          art: picture.url,
          url: null,
          kind: picture.kind,
          color: picture.color,
        }) - 1,
      )
    : strong(name);

// ! A sentence and what its markers name: links, people (a round avatar) and games, campaigns or
// rewards (their picture just left of their name, whatever the language's word order).
export type SentenceType = {
  text: string;
  links: TextLinkType[];
  people: TextPersonType[];
  categories: TextCategoryType[];
};

export const plainSentence = (text: string): SentenceType => ({
  text,
  links: [],
  people: [],
  categories: [],
});

// ! Wraps the words a translation writes for our browser extension (« {extension}l’extension{extension} »),
// so each language keeps its own grammar around a link only the code places.
export const EXTENSION_MARK = "\uE004";

// ! A name from the platform or the user (a campaign, a Drop, a reward) shown as plain text: kept
// as written, its digits part of the name and not a number to bold (`translate="no"`).
const NAME_DELIMITER = "\uE005";

// ! An amount of channel points: the login of the channel they are on (empty when they are no one
// channel's), then the amount.
const POINTS_DELIMITER = "\uE006";
const POINTS_LOGIN_END = "\uE007";

const EMPHASIS = "**";

const RICH_TEXT_TOKENS =
  /(\*\*|\uE000\d+\uE000|\uE001\d+\uE001|\uE002[^\uE002]*\uE002|\uE003\d+\uE003|\uE004[^\uE004]*\uE004|\uE005[^\uE005]*\uE005|\uE006[^\uE006]*\uE006)/;

const DELIMITERS = /[\uE000-\uE007]/g;

const POINTS_LOGINS = /\uE006[^\uE006\uE007]*\uE007/g;

export const escapeEmphasis = (value: string): string =>
  value.replace(DELIMITERS, "").replaceAll("*", "∗");

export const strong = (value: string | number): string =>
  `${EMPHASIS}${escapeEmphasis(String(value))}${EMPHASIS}`;

export const code = (value: string): string =>
  `${CODE_DELIMITER}${value.replace(DELIMITERS, "")}${CODE_DELIMITER}`;

// ! Every amount of channel points a sentence tells: its channel's points icon, then the amount in
// bold, on one line (`PointsAmount`).
export const pointsText = (amount: string, login?: string): string =>
  `${POINTS_DELIMITER}${login ?? ""}${POINTS_LOGIN_END}${escapeEmphasis(amount)}${POINTS_DELIMITER}`;

export const nameText = (value: string): string =>
  value ? `${NAME_DELIMITER}${value.replace(DELIMITERS, "")}${NAME_DELIMITER}` : "";

// ! The same sentence where no link may stand (a setup step, a tip): the names it links to, in bold.
export const withoutLinks = (text: string, links: TextLinkType[]): string =>
  links.reduce(
    (shown, { label }, index) => shown.replaceAll(linkMarker(index), strong(label)),
    text,
  );

// ! For attributes (`aria-label`, `title`) that cannot show markup; links, people and categories never reach them.
export const plainText = (text: string): string =>
  text.replace(POINTS_LOGINS, "").replaceAll(EMPHASIS, "").replace(DELIMITERS, "");

export enum RichTextPartKind {
  TEXT = "TEXT",
  STRONG = "STRONG",
  CODE = "CODE",
  LINK = "LINK",
  PERSON = "PERSON",
  CATEGORY = "CATEGORY",
  TERM = "TERM",
  EXTENSION = "EXTENSION",
  NAME = "NAME",
  POINTS = "POINTS",
}

export type RichTextPartType =
  | {
      kind:
        | RichTextPartKind.TEXT
        | RichTextPartKind.STRONG
        | RichTextPartKind.CODE
        | RichTextPartKind.NAME;
      text: string;
    }
  | { kind: RichTextPartKind.LINK; link: TextLinkType }
  | { kind: RichTextPartKind.PERSON; person: TextPersonType }
  | { kind: RichTextPartKind.CATEGORY; category: TextCategoryType }
  | { kind: RichTextPartKind.TERM; term: BrandTermType }
  | { kind: RichTextPartKind.EXTENSION; text: string }
  | { kind: RichTextPartKind.POINTS; login: string; text: string };

// ! Finds our brands in a run of text (`brandTerms`): what it leaves is plain or bold text.
export type TermSplitterType = (text: string) => (string | BrandTermType)[];

const NO_TERMS: TermSplitterType = (text) => [text];

const AMOUNT_SIGN = /[+\-\u2212\u2013]$/u;

// ! The sign a translation writes before an amount (« +{points} channel points ») is the amount's:
// it goes with it after the icon, never before.
const takeSign = (parts: RichTextPartType[]): string => {
  const previous = parts.at(-1);
  const sign =
    previous?.kind === RichTextPartKind.TEXT ? AMOUNT_SIGN.exec(previous.text)?.[0] : undefined;

  if (previous?.kind !== RichTextPartKind.TEXT || sign === undefined) {
    return "";
  }

  parts.pop();

  if (previous.text.length > sign.length) {
    parts.push({ ...previous, text: previous.text.slice(0, -sign.length) });
  }

  return sign;
};

export const parseRichText = (
  text: string,
  links: TextLinkType[],
  people: TextPersonType[],
  categories: TextCategoryType[],
  terms: TermSplitterType = NO_TERMS,
): RichTextPartType[] => {
  const parts: RichTextPartType[] = [];
  let bold = false;

  for (const token of text.split(RICH_TEXT_TOKENS)) {
    if (token === EMPHASIS) {
      bold = !bold;
    } else if (token.startsWith(LINK_DELIMITER)) {
      const link = links.at(Number(token.slice(1, -1)));

      if (link) {
        parts.push({ kind: RichTextPartKind.LINK, link });
      }
    } else if (token.startsWith(PERSON_DELIMITER)) {
      const person = people.at(Number(token.slice(1, -1)));

      if (person) {
        parts.push({ kind: RichTextPartKind.PERSON, person });
      }
    } else if (token.startsWith(CATEGORY_DELIMITER)) {
      const category = categories.at(Number(token.slice(1, -1)));

      if (category) {
        parts.push({ kind: RichTextPartKind.CATEGORY, category });
      }
    } else if (token.startsWith(CODE_DELIMITER)) {
      parts.push({ kind: RichTextPartKind.CODE, text: token.slice(1, -1) });
    } else if (token.startsWith(EXTENSION_MARK)) {
      parts.push({
        kind: RichTextPartKind.EXTENSION,
        text: token.slice(1, -1),
      });
    } else if (token.startsWith(NAME_DELIMITER)) {
      parts.push({ kind: RichTextPartKind.NAME, text: token.slice(1, -1) });
    } else if (token.startsWith(POINTS_DELIMITER)) {
      const [login, text] = token.slice(1, -1).split(POINTS_LOGIN_END);

      parts.push({
        kind: RichTextPartKind.POINTS,
        login,
        text: `${takeSign(parts)}${text}`,
      });
    } else if (token) {
      let words = "";

      const flush = (): void => {
        if (words) {
          parts.push({ kind: bold ? RichTextPartKind.STRONG : RichTextPartKind.TEXT, text: words });
          words = "";
        }
      };

      for (const piece of terms(token)) {
        // ! A bold run is a value or a control's name (« **Envoyer vers Kick Miner** »): a brand's
        // name in it stays a word of that name, one run with the words around it, as no link may
        // sit inside a control's text; a site's address written as a value stays its link.
        if (typeof piece !== "string" && !(bold && "brand" in piece)) {
          flush();
          parts.push({ kind: RichTextPartKind.TERM, term: piece });
        } else {
          words += typeof piece === "string" ? piece : piece.text;
        }
      }

      flush();
    }
  }

  return parts;
};

const SPACED_PUNCTUATION = / (?=[:;!?](?:\s|$))/g;

// ! French spaces its high punctuation: a plain space there would let « : » start a line alone.
export const heldPunctuation = (text: string): string => text.replace(SPACED_PUNCTUATION, "\u00a0");

// ! The punctuation that follows a part with no space before it (« Discord. », « kick.com, »,
// a French no-break space then « : »): a picture or a link is a box of its own, after which a line
// may break, so this punctuation travels with it (`RichText`), never alone at a line's start.
const LEADING_PUNCTUATION = /^[\u00a0\u202f]?\p{P}+/u;

const OPENING_MARKS = new Set(Object.values(QUOTE_MARKS).map(([opening]) => opening));

// ! The quotation mark that opens on a part (« “Prediction history” », its no-break
// space included): it travels with that part too, never alone at a line's end. Opening is told by
// position, not glyph (Finnish and Swedish ” open and close, Danish » opens): the text's start, a
// breaking space, an arrow or an East Asian character (no space there) before it, the part right
// after it. A closing French » after its no-break space is never one.
const BEFORE_OPENING =
  /[^\S\u00a0\u202f]|[\u2192\p{scx=Han}\p{scx=Hira}\p{scx=Kana}\uff01-\uff20]/u;

const openingHead = (text: string): string => {
  const padded = /[\u00a0\u202f]$/u.test(text) ? 1 : 0;
  const mark = text.at(-1 - padded) ?? "";
  const before = text.at(-2 - padded);

  return OPENING_MARKS.has(mark) && (before === undefined || BEFORE_OPENING.test(before))
    ? text.slice(-1 - padded)
    : "";
};

export type RichTextGluedPartType = { part: RichTextPartType; head: string; tail: string };

export const gluePunctuation = (parts: RichTextPartType[]): RichTextGluedPartType[] => {
  const glued: RichTextGluedPartType[] = [];

  for (const part of parts) {
    const previous = glued.at(-1);
    const tail =
      part.kind === RichTextPartKind.TEXT &&
      previous &&
      previous.part.kind !== RichTextPartKind.TEXT
        ? (LEADING_PUNCTUATION.exec(part.text)?.[0] ?? "")
        : "";

    if (previous && tail) {
      previous.tail = tail;
    }

    const head =
      part.kind !== RichTextPartKind.TEXT && previous?.part.kind === RichTextPartKind.TEXT
        ? openingHead(previous.part.text)
        : "";

    if (previous?.part.kind === RichTextPartKind.TEXT && head) {
      const rest = previous.part.text.slice(0, -head.length);

      if (rest) {
        previous.part = { ...previous.part, text: rest };
      } else {
        glued.pop();
      }
    }

    if (part.kind !== RichTextPartKind.TEXT || part.text.length > tail.length) {
      glued.push({
        part:
          tail && part.kind === RichTextPartKind.TEXT
            ? { ...part, text: part.text.slice(tail.length) }
            : part,
        head,
        tail: "",
      });
    }
  }

  return glued;
};

// ! The words a reader sees, for a copy in plain text: a link, a person or a category as its name.
export const richPlainText = (
  text: string,
  links: TextLinkType[],
  people: TextPersonType[],
  categories: TextCategoryType[],
): string =>
  parseRichText(text, links, people, categories)
    .map((part) => {
      switch (part.kind) {
        case RichTextPartKind.LINK:
          return part.link.label;
        case RichTextPartKind.PERSON:
          return part.person.name;
        case RichTextPartKind.CATEGORY:
          return part.category.name;
        case RichTextPartKind.TERM:
          return part.term.text;
        default:
          return part.text;
      }
    })
    .join("");
