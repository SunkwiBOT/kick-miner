import type { ImportTokenOutcomeType } from "../bindings/ImportTokenOutcomeType";
import type { TokenCheckType } from "../bindings/TokenCheckType";

export enum ImportLineStatus {
  PENDING = "PENDING",
  CHECKING = "CHECKING",
  VALID = "VALID",
  ALREADY_ADDED = "ALREADY_ADDED",
  REFRESHED = "REFRESHED",
  DUPLICATE = "DUPLICATE",
  INVALID = "INVALID",
  OTHER_ERROR = "OTHER_ERROR",
  NOT_IMPORTED = "NOT_IMPORTED",
}

export enum ImportStep {
  LIST = "LIST",
  SETTINGS = "SETTINGS",
  RESULT = "RESULT",
  WIZARD = "WIZARD",
}

export type ParsedTokenLineType = {
  token: string;
  status: ImportLineStatus.PENDING | ImportLineStatus.DUPLICATE;
};

export type TokenLineType = {
  token: string;
  status: ImportLineStatus;
  check: TokenCheckType | null;
  reason: string | null;
};

export type SentLineType = {
  token: string;
  check: TokenCheckType | null;
  outcome: ImportTokenOutcomeType;
  // ! The flow that owns this row and this row's index within that
  // flow's lines: a retry re-points the row at the new flow in place
  // instead of appending a copy, so there is never more than one row
  // per imported token.
  flowId: string;
  flowIndex: number;
};

export type ResultRowType = { line: SentLineType; index: number; outcome: ImportTokenOutcomeType };

export const parseTokenLines = (value: string): string[] =>
  value
    .split("\n")
    .map((line) => line.trim())
    .filter((line) => line !== "");

export const buildTokenLines = (tokens: string[]): ParsedTokenLineType[] => {
  const seen = new Set<string>();

  // ! Only an exact duplicate paste is caught here, before any check
  // request: two tokens that only differ by an `oauth:`/`OAuth ` prefix
  // or casing still each get checked, and `dedupeByAccount` below catches
  // them once the backend's own `parse_pasted_token` has resolved both to
  // the same account: no hand-mirrored copy of that parser here.
  return tokens.map((token) => {
    const key = token.trim();

    if (seen.has(key)) {
      return { token, status: ImportLineStatus.DUPLICATE };
    }

    seen.add(key);

    return { token, status: ImportLineStatus.PENDING };
  });
};

// ! A later line resolving to an account already seen among earlier,
// already-checked lines is marked a duplicate too: the raw-string dedupe
// above cannot catch two different tokens of the same account.
export const dedupeByAccount = <T extends { check: TokenCheckType | null }>(
  lines: (T & { status: ImportLineStatus })[],
): (T & { status: ImportLineStatus })[] => {
  const seen = new Set<string>();

  return lines.map((line) => {
    if (!line.check) {
      return line;
    }

    if (seen.has(line.check.login)) {
      return { ...line, status: ImportLineStatus.DUPLICATE };
    }

    seen.add(line.check.login);

    return line;
  });
};

// ! Never show a pasted token in full: a screenshot or a shoulder-surfed
// screen must not leak it. Scales down for a short input so at least one
// character on each side stays hidden.
export const maskToken = (token: string): string => {
  const visible = Math.min(4, Math.floor(token.length / 3));

  return visible < 1 ? "…" : `${token.slice(0, visible)}…${token.slice(-visible)}`;
};
