import { AccountState } from "../bindings/AccountState";
import { IconName } from "../icons.constants";
import { BadgeMeaning } from "../badge-meanings.constants";

export const ACCOUNT_STATE_ICONS: Record<AccountState, IconName> = {
  [AccountState.RUNNING]: IconName.PLAY,
  [AccountState.STARTING]: IconName.LOADER,
  [AccountState.IDLE]: IconName.HOURGLASS,
  [AccountState.PAUSED]: IconName.PAUSE,
  [AccountState.ERROR]: IconName.OCTAGON_X,
  [AccountState.WARNING]: IconName.ALERT,
};

export const ACCOUNT_STATE_MEANINGS: Record<AccountState, BadgeMeaning> = {
  [AccountState.RUNNING]: BadgeMeaning.ACTIVE,
  [AccountState.STARTING]: BadgeMeaning.PENDING,
  [AccountState.IDLE]: BadgeMeaning.OFF,
  [AccountState.PAUSED]: BadgeMeaning.PAUSED,
  [AccountState.ERROR]: BadgeMeaning.ERROR,
  [AccountState.WARNING]: BadgeMeaning.ATTENTION,
};

export const ACCOUNT_STATE_ICON_CLASSES: Record<AccountState, string> = {
  [AccountState.RUNNING]: "text-success-emphasis",
  [AccountState.STARTING]: "text-info-emphasis",
  [AccountState.IDLE]: "text-foreground",
  [AccountState.PAUSED]: "text-muted-foreground",
  [AccountState.ERROR]: "text-destructive",
  [AccountState.WARNING]: "text-warning-emphasis",
};

// ! The colour of the aura behind a sidebar row's right end, read as `currentColor`; idle has none.
export const ACCOUNT_STATE_AURA_CLASSES: Record<AccountState, string> = {
  [AccountState.RUNNING]: "text-success-emphasis",
  [AccountState.STARTING]: "text-info-emphasis",
  [AccountState.IDLE]: "hidden",
  [AccountState.PAUSED]: "text-muted-foreground opacity-75",
  [AccountState.ERROR]: "text-destructive",
  [AccountState.WARNING]: "text-warning-emphasis",
};

export enum PauseState {
  RUNNING = "RUNNING",
  PAUSED = "PAUSED",
  MIXED = "MIXED",
}

export enum PauseScope {
  ACCOUNT = "ACCOUNT",
  ALL = "ALL",
}
