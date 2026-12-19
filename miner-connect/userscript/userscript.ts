import { CHROME_WEB_STORE_URL, FIREFOX_ADDON_URL } from "../miner-connect.constants";
import {
  HANDOFF_PARAMETER,
  addressParts,
  encodeHandoff,
  readHandoff,
  type HandoffReadType,
} from "../protocol/handoff";
import {
  sendSession,
  type PostAnswerType,
  type PostJsonType,
  type SendResult,
} from "../protocol/miner-client";
import { KICK_PROVIDER } from "../protocol/providers/kick";
import { RichPartKind, richParts } from "../rich-text";
import { HANDOFF_REJECTIONS, SEND_RESULTS, Tone } from "../send-results";
import { ExtensionText, TEXT_VARIABLES, textVariables } from "../texts";
import { iconElement, type IconNameType } from "./userscript.icons";
import { USERSCRIPT_STYLES } from "./userscript.styles";

// ! Miner Connect as a userscript, for any userscript manager (Tampermonkey, ScriptCat,
// Violentmonkey, Greasemonkey, Userscripts, FireMonkey…): the same one-time session as the
// extension, read from kick.com's address before the page's own scripts run, confirmed in a card
// of its own, and sent with the manager's request, which asks the user once per miner address
// where the manager supports `@connect`. It reads the session from the page's cookie, the one
// Kick's own page sends, and nothing else; it shows nothing on a page opened without a session.

type GmResponseType = { status: number; responseText: string; finalUrl?: string };

type GmRequestType = (details: {
  method: "POST";
  url: string;
  headers: Record<string, string>;
  data: string;
  anonymous: boolean;
  redirect: "manual";
  timeout: number;
  onload: (response: GmResponseType) => void;
  onerror: () => void;
  ontimeout: () => void;
}) => void;

// ! The two APIs managers give: Greasemonkey 3's `GM_*` (Tampermonkey, ScriptCat,
// Violentmonkey…), Greasemonkey 4's promise-based `GM.*` (Greasemonkey, Userscripts, and the
// others too). Each name exists only when its `@grant` is granted.
declare const GM_xmlhttpRequest: GmRequestType | undefined;
declare const GM_getValue: ((key: string, fallback: string) => string) | undefined;
declare const GM_setValue: ((key: string, value: string) => void) | undefined;
declare const GM_deleteValue: ((key: string) => void) | undefined;
declare const GM:
  | {
      xmlHttpRequest: GmRequestType;
      getValue: (key: string, fallback: string) => Promise<string>;
      setValue: (key: string, value: string) => Promise<void>;
      deleteValue: (key: string) => Promise<void>;
    }
  | undefined;

const gmRequest: GmRequestType = (details) =>
  typeof GM_xmlhttpRequest === "function"
    ? GM_xmlhttpRequest(details)
    : (GM as NonNullable<typeof GM>).xmlHttpRequest(details);

const getValue = async (key: string, fallback: string): Promise<string> =>
  typeof GM_getValue === "function"
    ? GM_getValue(key, fallback)
    : (GM as NonNullable<typeof GM>).getValue(key, fallback);

const setValue = async (key: string, value: string): Promise<void> =>
  typeof GM_setValue === "function"
    ? GM_setValue(key, value)
    : (GM as NonNullable<typeof GM>).setValue(key, value);

const deleteValue = async (key: string): Promise<void> =>
  typeof GM_deleteValue === "function"
    ? GM_deleteValue(key)
    : (GM as NonNullable<typeof GM>).deleteValue(key);

// ! Written by the build (`build.mjs`): every language's texts, and the pictures, as data.
declare const USERSCRIPT_TEXTS: Record<string, Partial<Record<ExtensionText, string>>>;
declare const USERSCRIPT_ICON: string;
declare const USERSCRIPT_MINER_LOGO: string;
declare const USERSCRIPT_MINER_URL: string;

// ! Read once: the build writes the whole table where it is named.
const TEXTS = USERSCRIPT_TEXTS;
const REQUEST_TIMEOUT_MS = 20_000;
// ! A session kept over a reload (signed in meanwhile), in the manager's own storage: never the
// page's, which kick.com's scripts read.
const KEPT_KEY = "handoff";
const FALLBACK_LANGUAGE = "en";

const language = (): string => {
  const wanted = navigator.languages.length > 0 ? navigator.languages : [navigator.language];

  for (const tag of wanted) {
    const base = tag.split("-")[0];
    const match =
      Object.keys(TEXTS).find((known) => known.toLowerCase() === tag.toLowerCase()) ??
      Object.keys(TEXTS).find((known) => known.split("-")[0] === base);

    if (match) {
      return match;
    }
  }

  return FALLBACK_LANGUAGE;
};

const texts = TEXTS[language()];

const text = (key: ExtensionText, address = ""): string => {
  const variables = textVariables(KICK_PROVIDER, address);

  return TEXT_VARIABLES.reduce(
    (sentence, name) => sentence.replaceAll(`{${name}}`, variables[name]),
    texts[key] ?? TEXTS[FALLBACK_LANGUAGE][key] ?? "",
  );
};

// ! The address's own cookies go with it (`anonymous: false`), for Home Assistant's ingress and a
// reverse proxy's sign-in. A redirect is not followed where the manager can say so (`redirect`);
// elsewhere an answer from another address than the one asked counts as a sign-in's.
const gmPostJson: PostJsonType = (url, body) => {
  const { promise, resolve } = Promise.withResolvers<PostAnswerType>();

  gmRequest({
    method: "POST",
    url,
    headers: { "content-type": "application/json" },
    data: body,
    anonymous: false,
    redirect: "manual",
    timeout: REQUEST_TIMEOUT_MS,
    onload: (response) => {
      const redirected =
        (response.status >= 300 && response.status < 400) ||
        (response.finalUrl !== undefined && response.finalUrl !== url);
      let parsed: unknown = null;

      try {
        parsed = redirected ? null : JSON.parse(response.responseText);
      } catch (e: unknown) {
        console.warn("the miner's answer is not JSON", e);
      }

      resolve({ status: response.status, body: parsed, redirected });
    },
    onerror: () => resolve(null),
    ontimeout: () => resolve(null),
  });

  return promise;
};

const sessionToken = (): string | null => {
  const cookie = document.cookie
    .split("; ")
    .find((entry) => entry.startsWith(`${KICK_PROVIDER.sessionCookie}=`));

  return cookie ? decodeURIComponent(cookie.slice(KICK_PROVIDER.sessionCookie.length + 1)) : null;
};

const element = <K extends keyof HTMLElementTagNameMap>(
  tag: K,
  className: string,
  children: (Node | string)[] = [],
): HTMLElementTagNameMap[K] => {
  const node = document.createElement(tag);

  node.className = className;
  node.append(...children);

  return node;
};

// ! The miner's address in a sentence, in bold: whole when short, its origin alone when a long
// path follows (`addressBlock` shows it whole). The origin is never cut.
const hostElement = (address: string): HTMLElement => {
  const { origin, path, shortPath } = addressParts(address);

  return element("strong", "value", [shortPath === null ? `${origin}${path}` : origin]);
};

// ! A sentence with its bold parts and the miner's name as its link, as in the extension; the
// bold part that is `address` drawn by `hostElement`.
const sentence = (value: string, className: string, address = ""): HTMLParagraphElement =>
  element(
    "p",
    className,
    richParts(value, KICK_PROVIDER.minerName).map((part) => {
      if (part.kind === RichPartKind.STRONG) {
        return address !== "" && part.text === address
          ? hostElement(address)
          : element("strong", "value", [part.text]);
      }

      if (part.kind === RichPartKind.MINER) {
        const link = element("a", "miner", [
          Object.assign(document.createElement("img"), { src: USERSCRIPT_MINER_LOGO, alt: "" }),
          element("span", "", [part.text]),
        ]);

        link.href = USERSCRIPT_MINER_URL;
        link.target = "_blank";
        link.rel = "noreferrer";

        return link;
      }

      return part.text;
    }),
  );

// ! A button's icon and label, set again when its state changes.
const label = (node: HTMLButtonElement, icon: IconNameType, value: string): void => {
  node.replaceChildren(iconElement(icon), element("span", "", [value]));
};

const button = (
  value: string,
  kind: "primary" | "outline" | "ghost",
  icon: IconNameType,
  onclick: () => void,
): HTMLButtonElement => {
  const node = element("button", `button ${kind}`);

  label(node, icon, value);
  node.type = "button";
  node.addEventListener("click", (event) => {
    // ! Only the user's own click: a page script's synthetic one is ignored.
    if (event.isTrusted) {
      onclick();
    }
  });

  return node;
};

// ! A miner's address too long for a sentence, in its own code pane, as in the extension: the
// origin emphasised and always whole, the path muted, cut in its middle until « Show the whole
// address ». `null` for an address the sentence shows whole.
const addressBlock = (address: string): HTMLDivElement | null => {
  const { origin, path, shortPath } = addressParts(address);

  if (shortPath === null) {
    return null;
  }

  // ! A line may end before each `/`: between the path's parts, not inside one.
  const withBreaks = (value: string): (Node | string)[] =>
    value
      .split("/")
      .flatMap((part, index) =>
        index === 0 ? [part] : [document.createElement("wbr"), `/${part}`],
      );
  const shown = element("span", "path", withBreaks(shortPath));
  const toggle = button(text(ExtensionText.FULL_ADDRESS), "ghost", "expand", () => {
    const expanded = toggle.getAttribute("aria-expanded") !== "true";

    toggle.setAttribute("aria-expanded", String(expanded));
    shown.replaceChildren(...withBreaks(expanded ? path : shortPath));
    label(
      toggle,
      expanded ? "shrink" : "expand",
      text(expanded ? ExtensionText.SHORT_ADDRESS : ExtensionText.FULL_ADDRESS),
    );
  });

  toggle.setAttribute("aria-expanded", "false");

  return element("div", "address-block", [
    element("p", "address-text", [element("span", "origin", [origin]), shown]),
    toggle,
  ]);
};

// ! The token in its code pane, hidden until « Show », with « Copy » in its bar, as in the
// extension: the way in by hand wherever one click cannot go.
const tokenPane = (token: string): HTMLElement => {
  const HIDDEN = "•".repeat(32);
  const value = element("pre", "pane-value", [HIDDEN]);
  const reveal = button(text(ExtensionText.SHOW), "ghost", "eye", () => {
    const shown = value.textContent === HIDDEN;

    value.textContent = shown ? token : HIDDEN;
    label(reveal, shown ? "eyeOff" : "eye", text(shown ? ExtensionText.HIDE : ExtensionText.SHOW));
  });
  const copy = button(text(ExtensionText.COPY), "ghost", "copy", () => {
    void navigator.clipboard.writeText(token).then(() => {
      label(copy, "check", text(ExtensionText.COPIED));
    });
  });

  return element("figure", "pane", [
    element("figcaption", "pane-bar", [
      element("span", "pane-title", [text(ExtensionText.TOKEN_LABEL)]),
      reveal,
      copy,
    ]),
    value,
  ]);
};

// ! The card lives in a closed shadow root: the page can neither style nor read it.
const showCard = (read: HandoffReadType): void => {
  const host = document.createElement("div");
  const root = host.attachShadow({ mode: "closed" });
  const style = document.createElement("style");
  const card = element("section", "card");
  const close = (): void => host.remove();

  style.textContent = USERSCRIPT_STYLES;
  root.append(style, card);
  document.documentElement.append(host);

  const header = element("header", "header", [
    Object.assign(document.createElement("img"), { src: USERSCRIPT_ICON, alt: "" }),
    element("span", "name", [text(ExtensionText.NAME)]),
  ]);
  const body = element("div", "body");

  card.append(header, body);

  const token = sessionToken();

  if (!read.ok) {
    body.append(
      sentence(text(HANDOFF_REJECTIONS[read.rejection]), "error"),
      ...(token === null ? [] : [tokenPane(token)]),
      element("div", "actions", [button(text(ExtensionText.CANCEL), "outline", "x", close)]),
    );

    return;
  }

  const { handoff } = read;

  if (token === null) {
    void setValue(KEPT_KEY, `#${HANDOFF_PARAMETER}=${encodeHandoff(handoff)}`);
    // ! Signed out, or a session cookie kick.com keeps from scripts (HttpOnly): from the page both
    // look the same, so the card names both ways out, the extension reading the cookie itself.
    body.append(
      sentence(text(ExtensionText.USERSCRIPT_UNREADABLE), ""),
      element("div", "actions", [
        button(text(ExtensionText.RELOAD), "primary", "reload", () => window.location.reload()),
        button(text(ExtensionText.GET_EXTENSION), "outline", "external", () => {
          const url = /firefox/iu.test(navigator.userAgent)
            ? FIREFOX_ADDON_URL
            : CHROME_WEB_STORE_URL;

          window.open(url, "_blank", "noopener");
        }),
        button(text(ExtensionText.CANCEL), "outline", "x", () => {
          void deleteValue(KEPT_KEY);
          close();
        }),
      ]),
    );

    return;
  }

  const result = element("div", "result");
  const send = button(text(ExtensionText.SEND), "primary", "send", () => {
    send.disabled = true;
    cancel.disabled = true;
    label(send, "send", text(ExtensionText.SENDING));

    void sendSession(KICK_PROVIDER, handoff, token, gmPostJson).then((sent: SendResult) => {
      const answer = SEND_RESULTS[sent];

      result.replaceChildren(
        sentence(
          text(answer.text, handoff.origin),
          answer.tone === Tone.SUCCESS ? "success" : "error",
          handoff.origin,
        ),
      );

      if (answer.spent) {
        actions.replaceChildren(button(text(ExtensionText.CLOSE), "outline", "x", close));
      } else {
        send.disabled = false;
        cancel.disabled = false;
        label(send, "send", text(ExtensionText.SEND));
      }
    });
  });
  const cancel = button(text(ExtensionText.CANCEL), "outline", "x", close);
  const actions = element("div", "actions", [send, cancel]);

  body.append(
    sentence(text(ExtensionText.HANDOFF_QUESTION, handoff.origin), "question", handoff.origin),
    ...[addressBlock(handoff.origin)].filter((block) => block !== null),
    sentence(text(ExtensionText.HANDOFF_CHECK), "muted"),
    tokenPane(token),
    actions,
    result,
  );
};

// ! The fragment leaves the address at once, before the page's own scripts run; the manager's
// storage, promise-based in some managers, is read after.
const hash = window.location.hash;
const fromAddress = hash.startsWith(`#${HANDOFF_PARAMETER}=`);

if (fromAddress) {
  window.history.replaceState(
    window.history.state,
    "",
    `${window.location.pathname}${window.location.search}`,
  );
}

void (async () => {
  const fragment = fromAddress ? hash : await getValue(KEPT_KEY, "");

  if (!fragment) {
    return;
  }

  await deleteValue(KEPT_KEY);

  const read = readHandoff(fragment, Date.now());

  // ! A session kept over a reload that ran out meanwhile is dropped without a word.
  if (read !== null && (fromAddress || read.ok)) {
    if (document.readyState === "loading") {
      document.addEventListener("DOMContentLoaded", () => showCard(read), { once: true });
    } else {
      showCard(read);
    }
  }
})();
