import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { AccountState } from "../bindings/AccountState";
import { PauseState } from "./account-state.constants";

type PauseSettingsType = Pick<AccountSettingsType, "enabled" | "paused_until">;

export const scheduledPause = (settings: PauseSettingsType, now: number): boolean =>
  settings.paused_until !== undefined && Date.parse(settings.paused_until) > now;

export const userPaused = (settings: PauseSettingsType, now: number): boolean =>
  !settings.enabled || scheduledPause(settings, now);

export const pauseState = (settings: PauseSettingsType[], now: number): PauseState => {
  const paused = settings.filter((item) => userPaused(item, now)).length;

  if (paused === 0) {
    return PauseState.RUNNING;
  }

  return paused === settings.length ? PauseState.PAUSED : PauseState.MIXED;
};

// ! The miner's own state (an error or a warning decided by its core, the one its site reads too),
// with a pause the user set since that snapshot already shown.
export const accountState = (
  account: Pick<AccountSnapshotType, "state" | "settings">,
  now: number,
): AccountState => {
  if (account.state === AccountState.ERROR || account.state === AccountState.WARNING) {
    return account.state;
  }

  return userPaused(account.settings, now) ? AccountState.PAUSED : account.state;
};

// ! What a slot mines moves only while the account earns: running, or running with a warning.
export const accountEarning = (
  account: Pick<AccountSnapshotType, "state" | "settings">,
  now: number,
): boolean => {
  const state = accountState(account, now);

  return state === AccountState.RUNNING || state === AccountState.WARNING;
};
