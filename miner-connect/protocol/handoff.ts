import type { ProviderType } from "./providers/provider";

// ! A one-time session a miner's « Add an account » hands to the platform's tab it opens, in the
// address's fragment: a fragment never reaches the site's server, and the extension removes it
// from the address before the page's own scripts run. `origin` is where the miner listens: its
// dashboard's origin, with the path a reverse proxy may serve it under. `v` is the protocol
// version the miner wrote it in: absent on a session older than this field, read as 1.
export type HandoffType = { origin: string; nonce: string; expiresAt: number; v: number };

export const HANDOFF_PARAMETER = "miner-connect";

// ! The handoff and the request's shared protocol version: this build's own, and the newest a
// miner's session may carry before UPDATE_REQUIRED, not MALFORMED, turns it away.
export const PROTOCOL_VERSION = 1;

// ! A miner's session lasts 10 minutes (`CORE_LIMITS.kick_login_session_minutes`): one written
// to end much later, or with a nonce unlike the miner's 24 random bytes, came from somewhere else.
const MAX_LIFETIME_MS = 15 * 60_000;
const NONCE_PATTERN = /^[\w-]{16,128}$/u;

export enum HandoffRejection {
  MALFORMED = "MALFORMED",
  // ! Not an `http(s)://` address of a miner: a `javascript:`, `file:` or credential-carrying one.
  ORIGIN = "ORIGIN",
  // ! A plain `http://` address off this computer: anyone on the way could read the session.
  INSECURE = "INSECURE",
  EXPIRED = "EXPIRED",
  USED = "USED",
  // ! A newer miner's session, past this build's own PROTOCOL_VERSION: an older build cannot
  // read it safely, whatever shape it has taken since.
  UPDATE_REQUIRED = "UPDATE_REQUIRED",
}

export type HandoffReadType =
  { ok: true; handoff: HandoffType } | { ok: false; rejection: HandoffRejection };

const toBase64Url = (text: string): string =>
  btoa(String.fromCodePoint(...new TextEncoder().encode(text)))
    .replaceAll("+", "-")
    .replaceAll("/", "_")
    .replace(/=+$/u, "");

const fromBase64Url = (value: string): string => {
  const binary = atob(value.replaceAll("-", "+").replaceAll("_", "/"));

  return new TextDecoder("utf-8", { fatal: true }).decode(
    Uint8Array.from(binary, (char) => char.codePointAt(0) ?? 0),
  );
};

// ! `http(s)://host[:port][/path]` without its trailing slash, or `null` for anything else: no
// user name or password, query or fragment, which could make the shown address lie.
export const toMinerOrigin = (value: string): string | null => {
  if (!URL.canParse(value)) {
    return null;
  }

  const url = new URL(value);
  const plain = !url.username && !url.password && !url.search && !url.hash;

  return plain && (url.protocol === "http:" || url.protocol === "https:")
    ? `${url.origin}${url.pathname.replace(/\/+$/u, "")}`
    : null;
};

// ! The W3C's potentially trustworthy origins a miner can sit at: HTTPS, or plain HTTP to this
// very computer (`localhost`, a name under `.localhost`, `127.0.0.0/8`, `[::1]`), whose traffic
// never reaches a network.
export const isTrustworthyOrigin = (origin: string): boolean => {
  const { protocol, hostname } = new URL(origin);
  const host = hostname.toLowerCase();

  return (
    protocol === "https:" ||
    host === "localhost" ||
    host.endsWith(".localhost") ||
    host === "[::1]" ||
    /^127\.\d{1,3}\.\d{1,3}\.\d{1,3}$/u.test(host)
  );
};

// ! The host permission reaching a miner needs: its host alone, every port (Firefox's match
// patterns take no port).
export const originPatternOf = (origin: string): string => {
  const url = new URL(origin);

  return `${url.protocol}//${url.hostname}/*`;
};

// ! A miner's address as a question shows it: its origin always whole, since a look-alike host is
// the phishing to spot, and its path, which can run long (Home Assistant's ingress token), cut in
// its middle until the user asks for it whole. `shortPath` is `null` for a path short enough.
const PATH_HEAD = 22;
const PATH_TAIL = 8;

export type AddressPartsType = { origin: string; path: string; shortPath: string | null };

export const addressParts = (address: string): AddressPartsType => {
  const url = new URL(address);
  const path = url.pathname === "/" ? "" : url.pathname;

  return {
    origin: url.origin,
    path,
    shortPath:
      path.length > PATH_HEAD + PATH_TAIL + 1
        ? `${path.slice(0, PATH_HEAD)}…${path.slice(-PATH_TAIL)}`
        : null,
  };
};

export const encodeHandoff = (handoff: HandoffType): string => toBase64Url(JSON.stringify(handoff));

// ! The address a miner opens: the platform's site, with the session in its fragment.
export const handoffUrl = (provider: ProviderType, handoff: HandoffType): string =>
  `${provider.siteUrl}/#${HANDOFF_PARAMETER}=${encodeHandoff(handoff)}`;

// ! `null` when the fragment carries no session; otherwise the session, or why it is refused.
// Only the exact shape a miner writes passes: its origin already in canonical form.
export const readHandoff = (hash: string, now: number): HandoffReadType | null => {
  const prefix = `#${HANDOFF_PARAMETER}=`;

  if (!hash.startsWith(prefix)) {
    return null;
  }

  let value: unknown;

  try {
    value = JSON.parse(fromBase64Url(hash.slice(prefix.length)));
  } catch (e: unknown) {
    console.warn("a Miner Connect session could not be read", e);

    return { ok: false, rejection: HandoffRejection.MALFORMED };
  }

  if (typeof value !== "object" || value === null) {
    return { ok: false, rejection: HandoffRejection.MALFORMED };
  }

  const { origin, nonce, expiresAt, v } = value as Record<string, unknown>;

  // ! A message without a version counts as 1 (every miner before this field existed wrote one).
  if (v !== undefined && (typeof v !== "number" || !Number.isSafeInteger(v) || v < 1)) {
    return { ok: false, rejection: HandoffRejection.MALFORMED };
  }

  const version = v ?? 1;

  if (version > PROTOCOL_VERSION) {
    return { ok: false, rejection: HandoffRejection.UPDATE_REQUIRED };
  }

  if (
    typeof nonce !== "string" ||
    !NONCE_PATTERN.test(nonce) ||
    typeof expiresAt !== "number" ||
    !Number.isSafeInteger(expiresAt) ||
    expiresAt > now + MAX_LIFETIME_MS
  ) {
    return { ok: false, rejection: HandoffRejection.MALFORMED };
  }

  if (typeof origin !== "string" || toMinerOrigin(origin) !== origin) {
    return { ok: false, rejection: HandoffRejection.ORIGIN };
  }

  if (!isTrustworthyOrigin(origin)) {
    return { ok: false, rejection: HandoffRejection.INSECURE };
  }

  if (expiresAt <= now) {
    return { ok: false, rejection: HandoffRejection.EXPIRED };
  }

  return { ok: true, handoff: { origin, nonce, expiresAt, v: version } };
};
