import type { RewardType } from "../../../lib/catalogue/campaign.utils";
import { KEY_STORAGE_INVENTORY_SORT } from "../../../lib/state/storage.constants";
import { recallEntry, rememberEntry } from "../../../lib/state/storage.utils";
import { INVENTORY_SORTS, InventorySort } from "./inventory.constants";

const isInventorySort = (value: unknown): value is InventorySort =>
  INVENTORY_SORTS.some((sort) => sort === value);

export const savedInventorySort = (accountId: string): InventorySort =>
  recallEntry(KEY_STORAGE_INVENTORY_SORT, accountId, isInventorySort) ?? InventorySort.NEWEST;

export const saveInventorySort = (accountId: string, sort: InventorySort): void =>
  rememberEntry(KEY_STORAGE_INVENTORY_SORT, accountId, sort);

const byText = (a: string, b: string): number =>
  a.localeCompare(b, undefined, { sensitivity: "base", numeric: true });

const byGame = (a: RewardType, b: RewardType): number =>
  byText(a.campaign.category.name, b.campaign.category.name);

const byName = (a: RewardType, b: RewardType): number => byText(a.drop.name, b.drop.name);

// ! A reward whose date the platform never gave stays after every dated one, in both directions.
const byDate =
  (claimedAt: (reward: RewardType) => number | null, newestFirst: boolean) =>
  (a: RewardType, b: RewardType): number => {
    const aAt = claimedAt(a);
    const bAt = claimedAt(b);

    if (aAt === null || bAt === null) {
      return aAt === bAt ? 0 : aAt === null ? 1 : -1;
    }

    return newestFirst ? bAt - aAt : aAt - bAt;
  };

const chain =
  (...comparers: ((a: RewardType, b: RewardType) => number)[]) =>
  (a: RewardType, b: RewardType): number => {
    for (const compare of comparers) {
      const order = compare(a, b);

      if (order !== 0) {
        return order;
      }
    }

    return 0;
  };

export const sortRewards = (
  rewards: readonly RewardType[],
  sort: InventorySort,
  claimedAt: (reward: RewardType) => number | null,
): RewardType[] => {
  const newest = byDate(claimedAt, true);
  const comparers = {
    [InventorySort.NEWEST]: chain(newest, byGame, byName),
    [InventorySort.OLDEST]: chain(byDate(claimedAt, false), byGame, byName),
    [InventorySort.GAME]: chain(byGame, newest, byName),
    [InventorySort.NAME]: chain(byName, byGame, newest),
  };

  return [...rewards].sort(comparers[sort]);
};
