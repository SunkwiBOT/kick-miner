import { CORE_LIMITS } from "../lib/bindings/CoreLimitsCurrent";
import { ErrorApiMessage } from "../lib/bindings/ErrorApiMessage";
import { WatchSocketHost } from "../lib/bindings/WatchSocketHost";
import type { SharedErrorCodeType } from "../lib/errors/errors.utils";
import { t } from "../lib/i18n/i18n.svelte";
import { code, strong } from "../lib/text.utils";

// ! The error codes only Kick Miner's core answers with, beside the shared ones.
export const PLATFORM_ERROR_MESSAGES: Record<
  Exclude<ErrorApiMessage, SharedErrorCodeType>,
  (code: ErrorApiMessage) => string
> = {
  [ErrorApiMessage.KICK_UNAVAILABLE]: () => t.error_kick_unavailable(),
  [ErrorApiMessage.KICK_REJECTED]: () => t.error_kick_rejected(),
  [ErrorApiMessage.GAME_ACCOUNT_NOT_LINKED]: () => t.error_game_account_not_linked(),
  [ErrorApiMessage.WATCH_SOCKET_BLOCKED]: () =>
    t.error_watch_socket_blocked({ watchSocketHost: code(WatchSocketHost.WEBSOCKETS_KICK_COM) }),
  [ErrorApiMessage.WATCH_SOCKET_UNREACHABLE]: () =>
    t.error_watch_socket_unreachable({
      watchSocketHost: code(WatchSocketHost.WEBSOCKETS_KICK_COM),
    }),
  [ErrorApiMessage.REQUEST_BLOCKED]: () => t.error_request_blocked(),
  [ErrorApiMessage.KICK_LOGIN_NOT_ARMED]: () => t.error_kick_login_not_armed(),
  [ErrorApiMessage.KICK_LOGIN_PORT_BUSY]: () =>
    t.error_kick_login_port_busy({ port: strong(CORE_LIMITS.kick_login_default_port) }),
  [ErrorApiMessage.KICK_LOGIN_PROTOCOL_TOO_NEW]: () => t.error_kick_login_protocol_too_new(),
};

// ! A part of the platform fails on its side, or it answers and says no.
export const PLATFORM_FAILING = ErrorApiMessage.KICK_UNAVAILABLE;
export const PLATFORM_REFUSING = ErrorApiMessage.KICK_REJECTED;

// ! An account's problems that only signing it in again fixes: their notice has that button.
export const PLATFORM_SIGN_IN_ERRORS: readonly ErrorApiMessage[] = [];

export const PLATFORM_LOGGED_ERRORS: readonly ErrorApiMessage[] = [
  PLATFORM_FAILING,
  PLATFORM_REFUSING,
  ErrorApiMessage.REQUEST_BLOCKED,
  ErrorApiMessage.WATCH_SOCKET_BLOCKED,
  ErrorApiMessage.WATCH_SOCKET_UNREACHABLE,
];
