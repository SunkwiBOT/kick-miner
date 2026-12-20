import type { KickLoginStatusType } from "../bindings/KickLoginStatusType";
import { STORAGE_PREFIX } from "../state/storage.constants";

// ! `finish_kick_login` stamps the account it signed in in
// `KickLoginStatusType.completed_account_id`, with `refreshed` for one already listed, cleared by
// the next `arm_kick_login`: no other disarm (the deadline, a lock, a sign-out) sets it. Only a
// session this tab armed is read, or a previous one's mark would show as this one's.
export type KickSignedInType = { accountId: string; refreshed: boolean };

export const kickSignedIn = (
  status: Pick<KickLoginStatusType, "completed_account_id" | "refreshed">,
  armedHere: boolean,
): KickSignedInType | null =>
  armedHere && status.completed_account_id
    ? { accountId: status.completed_account_id, refreshed: status.refreshed }
    : null;

// ! A session « Add with Miner Connect » armed in this tab, until it ends: the page loaded again
// meanwhile (Home Assistant loads its app's frame again when kick.com takes the screen) still
// opens the setup of the account Miner Connect adds.
export type KickLoginPendingType = { expiresAt: number };

const KEY_PENDING = `${STORAGE_PREFIX}kickLoginPending`;

const isPending = (value: unknown): value is KickLoginPendingType =>
  typeof value === "object" &&
  value !== null &&
  typeof Reflect.get(value, "expiresAt") === "number";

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
