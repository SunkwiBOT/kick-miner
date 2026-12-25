import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { LeftOutReason } from "../bindings/LeftOutReason";
import type { QueueItemType } from "../bindings/QueueItemType";
import { campaignOf } from "../catalogue/catalogue.svelte";
import type { AccountCampaignType } from "./campaign-groups.utils";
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

// ! `at`: the campaigns kept out of the queue, by how many rows stand before them, in their order;
// `count`: all of them.
export type SkippedCampaignsType = {
  at: ReadonlyMap<number, AccountCampaignType[]>;
  count: number;
};

// ! `leftOut`: `leftOutCampaigns`. A campaign comes after every row ranked ahead of it, wherever the
// user moved them since, and after those placed by hand there. One already listed, placed by hand and
// only missing its pin, says why on its own row.
export const skippedCampaigns = (
  account: AccountSnapshotType,
  rows: FarmOrderRowType[],
  leftOut: ReadonlyMap<string, AccountCampaignType>,
): SkippedCampaignsType => {
  const places = new Map(rows.map(({ id }, index) => [id, index]));
  const at = new Map<number, AccountCampaignType[]>();
  const ahead = [0];
  let count = 0;

  for (const { campaign_id: id } of account.queue) {
    ahead.push(Math.max(ahead[ahead.length - 1], (places.get(id) ?? -1) + 1));
  }

  for (const { campaign_id: id, position } of account.left_out) {
    const entry = leftOut.get(id);

    if (!entry || places.has(id)) {
      continue;
    }

    let place = ahead[position] ?? rows.length;

    while (rows[place]?.queued === null) {
      place += 1;
    }

    const group = at.get(place);

    if (group) {
      group.push(entry);
    } else {
      at.set(place, [entry]);
    }

    count += 1;
  }

  return { at, count };
};

export enum QueueLineKind {
  CAMPAIGN = "CAMPAIGN",
  // ! « Skipped campaigns », the line that opens and closes the ones of its place.
  FOLD = "FOLD",
  SKIPPED = "SKIPPED",
}

export type QueueFoldType = {
  kind: QueueLineKind.FOLD;
  id: string;
  entries: AccountCampaignType[];
  open: boolean;
};

export type QueueLineType =
  | { kind: QueueLineKind.CAMPAIGN; id: string; queued: QueueItemType | null }
  | QueueFoldType
  | { kind: QueueLineKind.SKIPPED; id: string; entry: AccountCampaignType };

// ! The queue as it is drawn: its rows, the first `limit` of them, and between them the skipped
// campaigns, each group behind its fold; `null` hides them. Those after the last row come with the
// whole queue only.
export const queueLines = (
  rows: FarmOrderRowType[],
  skipped: SkippedCampaignsType | null,
  isOpen: (campaignId: string) => boolean,
  limit = Number.POSITIVE_INFINITY,
): QueueLineType[] => {
  const lines: QueueLineType[] = [];
  const end = Math.min(rows.length, limit);

  for (let place = 0; place <= end; place += 1) {
    const entries = place < end || end === rows.length ? skipped?.at.get(place) : undefined;

    if (entries) {
      const open = entries.some(({ campaign }) => isOpen(campaign.id));

      lines.push({
        kind: QueueLineKind.FOLD,
        id: `${QueueLineKind.FOLD}/${entries[0].campaign.id}`,
        entries,
        open,
      });

      if (open) {
        for (const entry of entries) {
          lines.push({ kind: QueueLineKind.SKIPPED, id: entry.campaign.id, entry });
        }
      }
    }

    if (place < end) {
      lines.push({ kind: QueueLineKind.CAMPAIGN, ...rows[place] });
    }
  }

  return lines;
};
