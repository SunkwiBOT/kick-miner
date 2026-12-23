import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { accountName, accountNames } from "./account-name";
import { RouteParam } from "../state/routes.constants";
import type { FilterGroupType } from "../state/tabs.utils";

// ! The accounts a filter shows are named by their login in the address, never their id: a
// renamed account's old address simply names nobody.
export const accountFilter = (accounts: AccountSnapshotType[]): FilterGroupType<string> => ({
  param: RouteParam.ACCOUNT,
  slug: (id) => accounts.find((a) => a.id === id)?.login ?? id,
});

export const accountIdOfLogin = (
  accounts: AccountSnapshotType[],
  login: string | null,
): string | null =>
  login === null ? null : (accounts.find((a) => a.login === login.toLowerCase())?.id ?? null);

export const accountOptions = (accounts: AccountSnapshotType[]) =>
  accounts.map((a) => ({
    value: a.id,
    label: accountName(a),
    image: a.avatar_url,
    names: accountNames(a),
  }));

export const visibleAccountIds = (accounts: AccountSnapshotType[], hidden: string[]): string[] =>
  accounts.map((a) => a.id).filter((id) => !hidden.includes(id));

export const queryAccountIds = (accountIds: string[], total: number): string[] | undefined =>
  accountIds.length === total ? undefined : accountIds;
