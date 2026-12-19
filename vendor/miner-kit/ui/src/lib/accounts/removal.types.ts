import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { CommandType } from "../bindings/CommandType";

// ! How the platform removes accounts: `revocable` when it can also end the account's session on
// the platform at the user's choice (`revokeLabel` names that choice, for one or several);
// `text` says what removing these accounts does, its accounts marked from 0.
export type AccountRemovalType = {
  revocable: (account: AccountSnapshotType) => boolean;
  revokeLabel: ((count: number) => string) | null;
  command: (account: AccountSnapshotType, revoke: boolean) => CommandType;
  text: (accounts: AccountSnapshotType[]) => string;
};
