import {
  CLAIMED_SORT_PARAM,
  InventorySort,
} from "../../components/account/inventory/inventory.constants";
import { KEY_STORAGE_INVENTORY_SORT, KEY_STORAGE_TABS } from "./storage.constants";
import { forget, recall } from "./storage.utils";
import { Page } from "./state.constants";
import { readSavedTabs } from "./tabs.utils";
import { viewName, type ViewType } from "./view-memory";

const readObject = (raw: string | null): object => {
  try {
    const parsed: unknown = JSON.parse(raw ?? "{}");

    return typeof parsed === "object" && parsed !== null && !Array.isArray(parsed) ? parsed : {};
  } catch (e: unknown) {
    return {};
  }
};

// ! What an older version kept in this browser alone (each page's last tabs, each account's sort
// of its claimed rewards), moved once into the app's store, then forgotten here.
export const movedViews = (): Map<string, ViewType> => {
  const moved = new Map<string, ViewType>();

  for (const [page, rows] of Object.entries(readSavedTabs(recall(KEY_STORAGE_TABS)))) {
    moved.set(
      viewName(page as Page),
      Object.fromEntries(
        Object.entries(rows).flatMap(([param, slug]) => (slug ? [[param, [slug]]] : [])),
      ),
    );
  }

  for (const [accountId, sort] of Object.entries(readObject(recall(KEY_STORAGE_INVENTORY_SORT)))) {
    const known = Object.values(InventorySort).find((value) => value === sort);

    if (known) {
      moved.set(viewName(Page.ACCOUNT_DROPS, accountId), {
        [CLAIMED_SORT_PARAM.param]: [CLAIMED_SORT_PARAM.slugs[known]],
      });
    }
  }

  forget(KEY_STORAGE_TABS);
  forget(KEY_STORAGE_INVENTORY_SORT);

  return moved;
};
