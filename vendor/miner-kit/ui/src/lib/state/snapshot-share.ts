import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { SnapshotType } from "../bindings/SnapshotType";
import { app } from "./app.svelte";

type TreeType = Record<string, unknown>;

const isTree = (value: unknown): value is TreeType => typeof value === "object" && value !== null;

const same = (a: unknown, b: unknown): boolean => {
  if (a === b) {
    return true;
  }

  if (!isTree(a) || !isTree(b) || Array.isArray(a) !== Array.isArray(b)) {
    return false;
  }

  const keys = Object.keys(a);

  if (keys.length !== Object.keys(b).length) {
    return false;
  }

  for (const key of keys) {
    if (!same(a[key], b[key]) || !Object.hasOwn(b, key)) {
      return false;
    }
  }

  return true;
};

// ! `next` with every part the server did not change since `known` kept as it is on screen
// (`shown`), so only what shows a changed part is worked out again.
const share = <T>(shown: T, known: T, next: T): T => {
  if (same(known, next)) {
    return shown;
  }

  if (
    !isTree(shown) ||
    !isTree(known) ||
    !isTree(next) ||
    Array.isArray(known) !== Array.isArray(next)
  ) {
    return next;
  }

  const from: TreeType = shown;
  const before: TreeType = known;
  const entries = Object.entries(next).map(([key, value]) => [
    key,
    isTree(value) && isTree(before[key]) ? share(from[key], before[key], value) : value,
  ]);

  return (
    Array.isArray(next) ? entries.map(([, value]) => value) : Object.fromEntries(entries)
  ) as T;
};

// ! The last snapshot received, and the account settings then put on screen: other ones there now
// are an edit made here since, which the server's own replace.
let known: SnapshotType | null = null;
let installed = new Map<string, AccountSettingsType>();

const byId = (accounts: AccountSnapshotType[]): Map<string, AccountSnapshotType> =>
  new Map(accounts.map((account) => [account.id, account]));

const shareAccounts = (
  shown: AccountSnapshotType[],
  before: AccountSnapshotType[],
  next: AccountSnapshotType[],
): AccountSnapshotType[] => {
  const shownById = byId(shown);
  const beforeById = byId(before);

  return next.map((account) => {
    const onScreen = shownById.get(account.id);
    const received = beforeById.get(account.id);

    if (!onScreen || !received) {
      return account;
    }

    const shared = share(onScreen, received, account);

    return onScreen.settings === installed.get(account.id)
      ? shared
      : { ...shared, settings: account.settings };
  });
};

export const showShared = (next: SnapshotType): void => {
  const shown = app.snapshot;

  if (shown && known) {
    const { settings, accounts, ...rest } = next;

    app.snapshot = {
      ...share<Omit<SnapshotType, "settings" | "accounts">>(shown, known, rest),
      settings,
      accounts: shareAccounts(shown.accounts, known.accounts, accounts),
    };
  } else {
    app.snapshot = next;
  }

  known = next;
  installed = new Map(app.snapshot.accounts.map((account) => [account.id, account.settings]));
};
