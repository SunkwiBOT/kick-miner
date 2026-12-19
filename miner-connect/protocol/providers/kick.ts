import { CORE_LIMITS } from "../../../ui/src/lib/bindings/CoreLimitsCurrent";
import { ErrorApiMessage } from "../../../ui/src/lib/bindings/ErrorApiMessage";
import type { KickLoginResponseType } from "../../../ui/src/lib/bindings/KickLoginResponseType";
import { KickLoginRoute } from "../../../ui/src/lib/bindings/KickLoginRoute";
import { SendResult } from "../miner-client";
import type { ProviderType } from "./provider";

const KICK_URL = "https://kick.com";

// ! Kick, for Kick Miner (this repo): its session is kick.com's `session_token` cookie, the one
// value the miner takes (`parse_pasted_session`, miner-core).
export const KICK_PROVIDER: ProviderType = {
  id: "kick",
  platform: "Kick",
  site: new URL(KICK_URL).hostname,
  siteUrl: KICK_URL,
  siteOrigins: [`${KICK_URL}/*`],
  sessionCookie: "session_token",
  minerName: "Kick Miner",
  desktopMinerUrl: `http://127.0.0.1:${CORE_LIMITS.kick_login_default_port}`,
  routes: { submit: KickLoginRoute.KICK_LOGIN },
  refusals: {
    [ErrorApiMessage.KICK_LOGIN_NOT_ARMED]: SendResult.EXPIRED,
    [ErrorApiMessage.INVALID_TOKEN]: SendResult.INVALID_TOKEN,
    [ErrorApiMessage.HTTPS_REQUIRED]: SendResult.INSECURE,
    [ErrorApiMessage.KICK_LOGIN_PROTOCOL_TOO_NEW]: SendResult.MINER_OUTDATED,
  },
  accepted: (body) =>
    typeof body === "object" &&
    body !== null &&
    typeof (body as Partial<KickLoginResponseType>).account_id === "string",
};
