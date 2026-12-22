import type { ProviderType } from "./protocol/providers/provider";

// ! Every text of the guide's drawing of the extension's popup: keys of Kick Miner's own
// `messages/*.json`, read by the guide through its own translations. A platform's names come from
// its provider, never from the texts themselves.
export enum ExtensionText {
  NAME = "extension_name",
  TOKEN_LABEL = "extension_token_label",
  TOKEN_HINT = "extension_token_hint",
  SHOW = "extension_show",
  COPY = "extension_copy",
  SEND = "extension_send",
  CANCEL = "extension_cancel",
  HANDOFF_QUESTION = "extension_handoff_question",
  HANDOFF_CHECK = "extension_handoff_check",
  HANDOFF_EXPIRED = "extension_handoff_expired",
  HTTPS_ONLY = "extension_https_only",
  PERMISSION_DENIED = "extension_permission_denied",
  RESULT_ADDED = "extension_result_added",
  RESULT_UNREACHABLE = "extension_result_unreachable",
  RESULT_INVALID_TOKEN = "extension_result_invalid_token",
  RESULT_SIGN_IN_REQUIRED = "extension_result_sign_in_required",
  RESULT_ERROR = "extension_result_error",
  // ! The miner answered KICK_LOGIN_PROTOCOL_TOO_NEW: it is older than this request.
  RESULT_MINER_OUTDATED = "extension_result_miner_outdated",
}

// ! A text's variables: every text gets them all, and uses the ones it names. `address` is the miner's address a session goes to.
export const TEXT_VARIABLES = ["miner", "platform", "site", "address"] as const;

export type TextVariablesType = Record<(typeof TEXT_VARIABLES)[number], string>;

export const textVariables = (provider: ProviderType, address = ""): TextVariablesType => ({
  miner: provider.minerName,
  platform: provider.platform,
  site: provider.site,
  address,
});

export type TextType = (key: ExtensionText, variables?: TextVariablesType) => string;
