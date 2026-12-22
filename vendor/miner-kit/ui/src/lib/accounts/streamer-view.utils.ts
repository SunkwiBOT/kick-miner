import { untrack } from "svelte";

import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { StreamerViewType } from "../bindings/StreamerViewType";

const indexes = new WeakMap<StreamerViewType[], Map<string, StreamerViewType>>();

export const streamerView = (
  account: AccountSnapshotType,
  login: string,
): StreamerViewType | undefined => {
  const views = account.streamers;
  let index = indexes.get(views);

  if (!index) {
    index = untrack(() => new Map(views.map((view) => [view.login, view])));
    indexes.set(views, index);
  }

  return index.get(login);
};
