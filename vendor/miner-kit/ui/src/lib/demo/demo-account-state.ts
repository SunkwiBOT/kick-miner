// ! The demo plays the core, which decides an account's state (`AccountStatus::state`). Its
// accounts only ever carry a lost sign-in (with its status) or a passing failure: any other
// problem reads as a warning here.
import { AccountState } from "../bindings/AccountState";
import { AccountStatus } from "../bindings/AccountStatus";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";

const STATUS_STATES: Record<AccountStatus, AccountState> = {
  [AccountStatus.STARTING]: AccountState.STARTING,
  [AccountStatus.MINING]: AccountState.RUNNING,
  [AccountStatus.IDLE]: AccountState.IDLE,
  [AccountStatus.PAUSED]: AccountState.PAUSED,
  [AccountStatus.LOGIN_REQUIRED]: AccountState.ERROR,
};

export const demoAccountState = (
  account: Pick<AccountSnapshotType, "status" | "problem">,
): AccountState =>
  account.problem && account.status !== AccountStatus.LOGIN_REQUIRED
    ? AccountState.WARNING
    : STATUS_STATES[account.status];
