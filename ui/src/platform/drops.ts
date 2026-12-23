import type { AccountSnapshotType } from "../lib/bindings/AccountSnapshotType";
import type { TimedDropType } from "../lib/bindings/TimedDropType";

export const dropDone = (drop: TimedDropType): boolean => drop.claimed;

// ! Kick has no repeated drop, no badge reward, no subscription goal and nothing that keeps a
// watch from starting: a drop is claimable once Kick says so.
export const dropRepeats: (drop: TimedDropType) => boolean = () => false;

export const dropPeriods: (drop: TimedDropType) => string | null = () => null;

export const dropOwned: (drop: TimedDropType) => boolean = () => false;

export const dropNeedsSub: (drop: TimedDropType) => boolean = () => false;

export const dropSubsRequired: (drop: TimedDropType) => number = () => 0;

export const dropSubsCounted: (drop: TimedDropType) => number = () => 0;

export const dropWatched = (drop: TimedDropType): boolean =>
  drop.current_minutes >= drop.required_minutes;

export const dropClaimable = (drop: TimedDropType): boolean => drop.claimable;

export const dropMinable: (drop: TimedDropType, account: AccountSnapshotType) => boolean = () =>
  true;

// ! The claim date the journal kept for a drop claimed here: Kick itself gives none.
export const dropClaimedAt = (account: AccountSnapshotType, dropId: string): string | null =>
  account.drop_dates[dropId] ?? null;
