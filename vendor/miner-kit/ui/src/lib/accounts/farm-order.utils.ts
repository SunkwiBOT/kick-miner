import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { LeftOutReason } from "../bindings/LeftOutReason";
import type { QueueItemType } from "../bindings/QueueItemType";
import { campaignOf } from "../catalogue/catalogue.svelte";
import { miningOrder, reorderBy } from "./changes.utils";

// ! `queued` is null for a campaign placed by hand that a row taking only the pinned ones keeps
// out: it keeps its place in the order and says why it waits.
export type FarmOrderRowType = { id: string; queued: QueueItemType | null };

export const farmOrder = (account: AccountSnapshotType): FarmOrderRowType[] => {
  const placed = new Set(account.settings.farm.campaign_order);
  const rows: FarmOrderRowType[] = account.queue.map((item) => ({
    id: item.campaign_id,
    queued: item,
  }));

  for (const { campaign_id: id, reason } of account.left_out) {
    if (reason === LeftOutReason.NOT_PINNED && placed.has(id) && campaignOf(account, id)) {
      rows.push({ id, queued: null });
    }
  }

  return reorderBy(rows, (row) => row.id, miningOrder(account.settings, account));
};
