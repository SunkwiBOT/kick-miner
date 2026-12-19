import type { KickLoginRequestType } from "../../ui/src/lib/bindings/KickLoginRequestType";
import type { ProviderType } from "./providers/provider";
import { PROTOCOL_VERSION, type HandoffType } from "./handoff";

export enum SendResult {
  ADDED = "ADDED",
  // ! The miner's session ended, or its nonce was already used: a new one is needed.
  EXPIRED = "EXPIRED",
  UNREACHABLE = "UNREACHABLE",
  INVALID_TOKEN = "INVALID_TOKEN",
  // ! The browser was not allowed to reach the miner's address: nothing was sent.
  DENIED = "DENIED",
  // ! A sign-in in front of the miner turned it away (Home Assistant's own, a reverse proxy's):
  // it is not open at that address in this browser.
  SIGN_IN_REQUIRED = "SIGN_IN_REQUIRED",
  // ! The miner takes a session only over HTTPS or from this computer.
  INSECURE = "INSECURE",
  // ! The miner is older than this request: it cannot be read past its own maximum supported
  // version. The nonce is not spent: a new send, once the miner is updated, can still use it.
  MINER_OUTDATED = "MINER_OUTDATED",
  ERROR = "ERROR",
}

// ! The answers after which the session is gone: the miner took its nonce (added, or Kick refused
// the token, or it wanted HTTPS) or no longer has it. Any other leaves it to be sent again.
export const SPENT_RESULTS: ReadonlySet<SendResult> = new Set([
  SendResult.ADDED,
  SendResult.EXPIRED,
  SendResult.INVALID_TOKEN,
  SendResult.INSECURE,
]);
// ! MINER_OUTDATED is deliberately not above: the miner refused without consuming the nonce.

// ! One JSON POST, answered with its status and body, `redirected` when the answer sent it on
// to another address (never followed: the session would go there too), or `null` when nothing
// answered: `fetch` in the extension, `GM_xmlhttpRequest` in the userscript.
export type PostAnswerType = { status: number; body: unknown; redirected: boolean } | null;

export type PostJsonType = (url: string, body: string) => Promise<PostAnswerType>;

// ! The sign-in in front of a miner answers with its own refusal, never a miner's code.
const SIGN_IN_STATUSES: ReadonlySet<number> = new Set([401, 403, 407]);

// ! The address's own cookies go with it: Home Assistant's ingress and a reverse proxy's sign-in
// let the request through only with them, and the browser sends a site's cookies nowhere else.
// A redirect is never followed: it could carry the session to another address.
export const fetchPostJson =
  (fetchImpl: typeof fetch): PostJsonType =>
  async (url, body) => {
    let response: Response;

    try {
      response = await fetchImpl(url, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body,
        credentials: "include",
        redirect: "manual",
        cache: "no-store",
        referrerPolicy: "no-referrer",
      });
    } catch (e: unknown) {
      console.warn("the miner could not be reached", e);

      return null;
    }

    const redirected = response.type === "opaqueredirect";

    return {
      status: response.status,
      body: redirected ? null : await response.json().catch(() => null),
      redirected,
    };
  };

// ! The request shape is the miners' shared contract (Kick Miner's bindings are its reference):
// the session's nonce, then the platform session itself.
export const sendSession = async (
  provider: ProviderType,
  handoff: HandoffType,
  session: string,
  post: PostJsonType,
): Promise<SendResult> => {
  const request: KickLoginRequestType = { session, nonce: handoff.nonce, v: PROTOCOL_VERSION };
  const answer = await post(`${handoff.origin}${provider.routes.submit}`, JSON.stringify(request));

  if (answer === null) {
    return SendResult.UNREACHABLE;
  }

  const code =
    typeof answer.body === "object" && answer.body !== null && "code" in answer.body
      ? answer.body.code
      : undefined;

  if (typeof code === "string") {
    return provider.refusals[code] ?? SendResult.ERROR;
  }

  if (answer.redirected || SIGN_IN_STATUSES.has(answer.status)) {
    return SendResult.SIGN_IN_REQUIRED;
  }

  // ! A page answering in the miner's place (a sign-in form served with 200) added nothing.
  return answer.status >= 200 && answer.status < 300 && provider.accepted(answer.body)
    ? SendResult.ADDED
    : SendResult.ERROR;
};
