export enum InventorySort {
  NEWEST = "NEWEST",
  OLDEST = "OLDEST",
  GAME = "GAME",
  NAME = "NAME",
}

export const INVENTORY_SORTS: readonly InventorySort[] = Object.values(InventorySort);
