import axios from "axios";

import type { ApiErrorType } from "../bindings/ApiErrorType";
import { ErrorApiMessage } from "../bindings/ErrorApiMessage";
import { ForwardedHeader } from "../bindings/ForwardedHeader";
import { t } from "../i18n/i18n.svelte";
import { siteHost } from "../site-account/site.utils";
import { PLATFORM_ERROR_MESSAGES, PLATFORM_LOGGED_ERRORS } from "../../platform/errors";
import { DATA_HOST } from "../../platform/platform.constants";
import { code, strong } from "../text.utils";

class ApiError extends Error {
  readonly code: ErrorApiMessage;

  constructor(code: ErrorApiMessage) {
    super(code);
    this.code = code;
  }
}

const CODES: ReadonlySet<string> = new Set(Object.values(ErrorApiMessage));

const isErrorCode = (value: unknown): value is ErrorApiMessage =>
  typeof value === "string" && CODES.has(value);

const codeOf = (payload: unknown): ErrorApiMessage | null =>
  typeof payload === "object" && payload !== null && "code" in payload && isErrorCode(payload.code)
    ? payload.code
    : null;

export const toApiError = (error: unknown): ApiError => {
  if (error instanceof ApiError) {
    return error;
  }

  if (axios.isAxiosError<ApiErrorType>(error)) {
    if (!error.response) {
      return new ApiError(ErrorApiMessage.SERVER_UNREACHABLE);
    }

    return new ApiError(codeOf(error.response.data) ?? ErrorApiMessage.UNKNOWN_ERROR);
  }

  return new ApiError(codeOf(error) ?? ErrorApiMessage.UNKNOWN_ERROR);
};

type MessageType = (code: ErrorApiMessage) => string;

// ! The codes every platform's core answers with; the platform's own come from `platform/errors`.
const SHARED_MESSAGES = {
  [ErrorApiMessage.NETWORK_ERROR]: () => t.error_network(),
  [ErrorApiMessage.DATA_BLOCKED]: () => t.error_data_blocked({ dataHost: code(DATA_HOST) }),
  [ErrorApiMessage.SESSION_EXPIRED]: () => t.error_session_expired(),
  [ErrorApiMessage.INVALID_RESPONSE]: () => t.error_invalid_response(),
  [ErrorApiMessage.STORAGE_ERROR]: () => t.error_storage(),
  [ErrorApiMessage.NEWER_DATA]: () => t.error_newer_data(),
  [ErrorApiMessage.VAULT_LOCKED]: () => t.error_vault_locked(),
  [ErrorApiMessage.WRONG_PASSPHRASE]: () => t.error_wrong_passphrase(),
  [ErrorApiMessage.INVALID_VAULT]: () => t.error_invalid_vault(),
  [ErrorApiMessage.UNKNOWN_ACCOUNT]: () => t.error_unknown_account(),
  [ErrorApiMessage.UNKNOWN_CHANNEL]: () => t.error_unknown_channel(),
  [ErrorApiMessage.INVALID_PROXY]: () => t.error_invalid_proxy(),
  [ErrorApiMessage.PROXY_UNREADABLE]: () => t.error_proxy_unreadable(),
  [ErrorApiMessage.INVALID_STREAMER_LOGIN]: () => t.error_invalid_streamer_login(),
  [ErrorApiMessage.OWN_CHANNEL]: () => t.own_channel_reason(),
  [ErrorApiMessage.PASSPHRASE_REQUIRED]: () => t.error_passphrase_required(),
  [ErrorApiMessage.NOTIFICATION_FAILED]: () => t.error_notification_failed(),
  [ErrorApiMessage.WEBHOOK_LOCAL_ADDRESS]: () =>
    t.error_webhook_local_address({ setting: strong(t.settings_webhook_allow_local()) }),
  [ErrorApiMessage.CATALOG_RATE_LIMITED]: () => t.error_catalog_rate_limited(),
  [ErrorApiMessage.UNAUTHORIZED]: () => t.error_dashboard_unauthorized(),
  [ErrorApiMessage.WRONG_PASSWORD]: () => t.auth_wrong(),
  [ErrorApiMessage.TOO_MANY_ATTEMPTS]: () => t.error_too_many_attempts(),
  [ErrorApiMessage.ACTION_RATE_LIMITED]: () => t.error_action_rate_limited(),
  [ErrorApiMessage.INVALID_TOKEN]: () => t.error_invalid_token(),
  [ErrorApiMessage.OPEN_URL_REFUSED]: () => t.error_open_url_refused(),
  [ErrorApiMessage.OPEN_URL_FAILED]: () => t.error_open_url_failed(),
  [ErrorApiMessage.MISSING_PERMISSION]: () => t.error_missing_permission(),
  [ErrorApiMessage.APP_ONLY]: () => t.error_app_only(),
  [ErrorApiMessage.ACCOUNT_UNREACHABLE]: () =>
    t.error_account_unreachable({ domain: strong(siteHost()) }),
  [ErrorApiMessage.ACCOUNT_SIGNED_OUT]: () =>
    t.error_account_signed_out({ domain: strong(siteHost()) }),
  [ErrorApiMessage.ACCOUNT_REFUSED]: () => t.error_account_refused({ domain: strong(siteHost()) }),
  [ErrorApiMessage.HTTPS_REQUIRED]: () => t.error_https_required(),
  [ErrorApiMessage.FORWARDED_FOR_REQUIRED]: () =>
    t.error_forwarded_for_required({ forwardedForHeader: code(ForwardedHeader.X_FORWARDED_FOR) }),
  [ErrorApiMessage.PROXY_NOT_LOCAL]: () => t.error_proxy_not_local(),
  [ErrorApiMessage.HOST_NOT_ALLOWED]: () => t.error_host_not_allowed(),
  [ErrorApiMessage.CROSS_SITE_REQUEST]: () => t.error_cross_site_request(),
  [ErrorApiMessage.UPDATE_SIGNATURE_REFUSED]: () => t.error_update_signature_refused(),
  [ErrorApiMessage.UPDATE_INSTALL_FAILED]: () => t.error_update_install_failed(),
  [ErrorApiMessage.INVALID_REQUEST]: () => t.error_invalid_request(),
  [ErrorApiMessage.INVALID_TEMPLATE]: () => t.error_invalid_template(),
  [ErrorApiMessage.NOT_FOUND]: () => t.error_not_found(),
  [ErrorApiMessage.NOT_SUPPORTED]: () => t.error_not_supported(),
  [ErrorApiMessage.SERVER_UNREACHABLE]: () => t.error_server_unreachable(),
  [ErrorApiMessage.UNKNOWN_ERROR]: (code) => t.error_unknown({ errorCode: code }),
} satisfies Partial<Record<ErrorApiMessage, MessageType>>;

export type SharedErrorCodeType = keyof typeof SHARED_MESSAGES;

const MESSAGES: Record<ErrorApiMessage, MessageType> = {
  ...SHARED_MESSAGES,
  ...PLATFORM_ERROR_MESSAGES,
};

// ! The failures the miner writes in its technical logs, with more than their sentence here; what
// it refuses on its own, and what never reached it, says all there is to know.
const LOGGED_ERRORS: ReadonlySet<ErrorApiMessage> = new Set([
  ErrorApiMessage.NETWORK_ERROR,
  ErrorApiMessage.DATA_BLOCKED,
  ErrorApiMessage.SESSION_EXPIRED,
  ErrorApiMessage.INVALID_RESPONSE,
  ErrorApiMessage.STORAGE_ERROR,
  ErrorApiMessage.INVALID_VAULT,
  ErrorApiMessage.NOTIFICATION_FAILED,
  ErrorApiMessage.ACCOUNT_UNREACHABLE,
  ErrorApiMessage.ACCOUNT_REFUSED,
  ErrorApiMessage.UPDATE_INSTALL_FAILED,
  ErrorApiMessage.OPEN_URL_FAILED,
  ...PLATFORM_LOGGED_ERRORS,
]);

export const isLogged = (code: ErrorApiMessage): boolean => LOGGED_ERRORS.has(code);

export const describeCode = (code: ErrorApiMessage): string => MESSAGES[code](code);

export const describeError = (error: unknown): string => describeCode(toApiError(error).code);
