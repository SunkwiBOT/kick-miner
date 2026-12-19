import { HandoffRejection } from "./protocol/handoff";
import { SPENT_RESULTS, SendResult } from "./protocol/miner-client";
import { ExtensionText } from "./texts";

export enum Tone {
  SUCCESS = "SUCCESS",
  ERROR = "ERROR",
}

// ! What a send answers, in words, for the userscript and the guide's drawing of the popup, and
// whether the session is spent by it (`SPENT_RESULTS`).
const sendResult = (text: ExtensionText, tone: Tone, result: SendResult) => ({
  text,
  tone,
  spent: SPENT_RESULTS.has(result),
});

export const SEND_RESULTS: Record<SendResult, { text: ExtensionText; tone: Tone; spent: boolean }> =
  {
    [SendResult.ADDED]: sendResult(ExtensionText.RESULT_ADDED, Tone.SUCCESS, SendResult.ADDED),
    [SendResult.EXPIRED]: sendResult(ExtensionText.HANDOFF_EXPIRED, Tone.ERROR, SendResult.EXPIRED),
    [SendResult.INVALID_TOKEN]: sendResult(
      ExtensionText.RESULT_INVALID_TOKEN,
      Tone.ERROR,
      SendResult.INVALID_TOKEN,
    ),
    [SendResult.UNREACHABLE]: sendResult(
      ExtensionText.RESULT_UNREACHABLE,
      Tone.ERROR,
      SendResult.UNREACHABLE,
    ),
    [SendResult.DENIED]: sendResult(ExtensionText.PERMISSION_DENIED, Tone.ERROR, SendResult.DENIED),
    [SendResult.SIGN_IN_REQUIRED]: sendResult(
      ExtensionText.RESULT_SIGN_IN_REQUIRED,
      Tone.ERROR,
      SendResult.SIGN_IN_REQUIRED,
    ),
    [SendResult.INSECURE]: sendResult(ExtensionText.HTTPS_ONLY, Tone.ERROR, SendResult.INSECURE),
    [SendResult.MINER_OUTDATED]: sendResult(
      ExtensionText.RESULT_MINER_OUTDATED,
      Tone.ERROR,
      SendResult.MINER_OUTDATED,
    ),
    [SendResult.ERROR]: sendResult(ExtensionText.RESULT_ERROR, Tone.ERROR, SendResult.ERROR),
  };

// ! A session the userscript will not send, in words: one that could not come from a miner, or
// one whose time or single use is over.
export const HANDOFF_REJECTIONS: Record<HandoffRejection, ExtensionText> = {
  [HandoffRejection.MALFORMED]: ExtensionText.HANDOFF_INVALID,
  [HandoffRejection.ORIGIN]: ExtensionText.HANDOFF_INVALID,
  [HandoffRejection.INSECURE]: ExtensionText.HTTPS_ONLY,
  [HandoffRejection.EXPIRED]: ExtensionText.HANDOFF_EXPIRED,
  [HandoffRejection.USED]: ExtensionText.HANDOFF_EXPIRED,
  [HandoffRejection.UPDATE_REQUIRED]: ExtensionText.HANDOFF_UPDATE_REQUIRED,
};
