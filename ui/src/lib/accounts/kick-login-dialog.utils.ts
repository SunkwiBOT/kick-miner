import { STORAGE_PREFIX } from "../state/storage.constants";

// ! `finish_kick_login` stamps the account it added in
// `KickLoginStatusType.completed_account_id`, cleared by the next
// `arm_kick_login`: no other disarm (the deadline, a lock, a sign-out) sets it.
export type KickLoginDialogDerivedType = {
  newAccountId: string | null;
  reauthenticated: boolean;
};

export const deriveKickLoginDialogState = (
  completedAccountId: string | null,
  knownAccountIds: string[] | null,
): KickLoginDialogDerivedType => {
  if (completedAccountId === null || knownAccountIds === null) {
    return { newAccountId: null, reauthenticated: false };
  }

  return knownAccountIds.includes(completedAccountId)
    ? { newAccountId: null, reauthenticated: true }
    : { newAccountId: completedAccountId, reauthenticated: false };
};

// ! The accounts known when « Add with Miner Connect » armed its sign-in, until that session
// ends, kept for this tab: the page loaded again meanwhile (Home Assistant loads its app's frame
// again when kick.com takes the screen) still opens the setup of the account Miner Connect adds.
export type KickLoginPendingType = { known: string[]; expiresAt: number };

const KEY_PENDING = `${STORAGE_PREFIX}kickLoginPending`;

const isPending = (value: unknown): value is KickLoginPendingType => {
  if (typeof value !== "object" || value === null) {
    return false;
  }

  const known: unknown = Reflect.get(value, "known");

  return (
    Array.isArray(known) &&
    known.every((id: unknown) => typeof id === "string") &&
    typeof Reflect.get(value, "expiresAt") === "number"
  );
};

export const rememberKickLoginPending = (pending: KickLoginPendingType): void => {
  try {
    sessionStorage.setItem(KEY_PENDING, JSON.stringify(pending));
  } catch (e: unknown) {
    // ! Storage can be off (private window): a page loaded again then opens no setup by itself.
  }
};

export const forgetKickLoginPending = (): void => {
  try {
    sessionStorage.removeItem(KEY_PENDING);
  } catch (e: unknown) {
    // ! Nothing kept, nothing to forget.
  }
};

export const recallKickLoginPending = (now: number): KickLoginPendingType | null => {
  let value: unknown;

  try {
    value = JSON.parse(sessionStorage.getItem(KEY_PENDING) ?? "null");
  } catch (e: unknown) {
    return null;
  }

  return isPending(value) && value.expiresAt > now ? value : null;
};
