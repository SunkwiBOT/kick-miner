import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { ownChannel } from "../../platform/links";

// ! The platform credits neither points nor Drops on an account's own channel, told by its
// channel id (`ChannelType.id`) in any case, as the core compares it, whatever its name reads now.
export const ownsChannel = (account: AccountSnapshotType, channelId: string | undefined): boolean =>
  sameChannel(ownChannel(account), channelId);

const sameChannel = (own: string | null, channelId: string | undefined): boolean =>
  own !== null && channelId !== undefined && own.toLowerCase() === channelId.toLowerCase();

// ! None of these accounts is offered a channel one of them owns.
export const ownedByAny = (
  accounts: AccountSnapshotType[],
  channelId: string | undefined,
): boolean => accounts.some((account) => ownsChannel(account, channelId));

// ! What a typed search names exactly: the channel's login or its display name.
export const searchesChannel = (
  query: string,
  channel: { login: string; display_name: string },
): boolean => {
  const typed = query.trim().replace(/^@/, "").toLowerCase();

  return typed === channel.login.toLowerCase() || typed === channel.display_name.toLowerCase();
};
