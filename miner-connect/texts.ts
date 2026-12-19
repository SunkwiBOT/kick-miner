import type { ProviderType } from "./protocol/providers/provider";

// ! Every text of the userscript and of the guide's drawing of the extension's popup: keys of Kick
// Miner's own `messages/*.json`, written into the userscript at build time (`userscript/build.mjs`)
// and read by the guide through its own translations. A platform's names come from its provider,
// never from the texts themselves.
export enum ExtensionText {
  NAME = "extension_name",
  STORE_SUMMARY = "extension_store_summary",
  TOKEN_LABEL = "extension_token_label",
  TOKEN_HINT = "extension_token_hint",
  SHOW = "extension_show",
  HIDE = "extension_hide",
  FULL_ADDRESS = "extension_full_address",
  SHORT_ADDRESS = "extension_short_address",
  COPY = "extension_copy",
  COPIED = "extension_copied",
  SEND = "extension_send",
  SENDING = "extension_sending",
  CANCEL = "extension_cancel",
  CLOSE = "extension_close",
  HANDOFF_QUESTION = "extension_handoff_question",
  HANDOFF_CHECK = "extension_handoff_check",
  HANDOFF_INVALID = "extension_handoff_invalid",
  HANDOFF_EXPIRED = "extension_handoff_expired",
  // ! A session naming a protocol version this build's own PROTOCOL_VERSION has not reached yet.
  HANDOFF_UPDATE_REQUIRED = "extension_handoff_update_required",
  HTTPS_ONLY = "extension_https_only",
  USERSCRIPT_UNREADABLE = "extension_userscript_unreadable",
  GET_EXTENSION = "extension_get_extension",
  RELOAD = "extension_reload",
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
