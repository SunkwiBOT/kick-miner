import type { AccountSnapshotType } from "../lib/bindings/AccountSnapshotType";

export const channelUrl = (login: string): string => `https://kick.com/${login}`;

export const ownChannel = (account: AccountSnapshotType): string | null =>
  account.own_channel ?? null;
