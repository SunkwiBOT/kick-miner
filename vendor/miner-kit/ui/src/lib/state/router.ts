import { isTauri } from "../api/tauri";
import type { SnapshotType } from "../bindings/SnapshotType";
import { account, app } from "./app.svelte";
import {
  followBrowserAddress,
  queryParams,
  replaceQuery,
  replaceSection,
  requestSection,
} from "./address.svelte";
import { FILTER_PARAMS, PAGE_SECTIONS } from "./routes.constants";
import { addressOf, parseRoute, routePath } from "./routes.utils";
import { ACCOUNT_PAGES, HistoryMode, MouseButton, Page } from "./state.constants";
import { closeSheets } from "./sheets";
import { KEY_STORAGE_ACCOUNT, KEY_STORAGE_TABS } from "./storage.constants";
import { recall, remember } from "./storage.utils";
import { filterOfSlugs, readSavedTabs, slugsOfFilter, tabOfSlug, withSavedTab } from "./tabs.utils";
import type { FilterGroupType, SavedTabsType, TabGroupType } from "./tabs.utils";

export const isAccountPage = (page: Page): boolean => ACCOUNT_PAGES.has(page);

let savedTabs: SavedTabsType = {};

// ! The address's tab first, then the one this row showed last on this page (a filter's never).
export const openTab = <T extends string | number>(
  group: TabGroupType<T>,
  tabs: readonly T[],
  fallback: T,
): T =>
  tabOfSlug(group, tabs, queryParams().get(group.param)) ??
  (FILTER_PARAMS.has(group.param)
    ? undefined
    : tabOfSlug(group, tabs, savedTabs[app.page]?.[group.param])) ??
  fallback;

export const showTab = <T extends string | number>(group: TabGroupType<T>, tab: T): void => {
  const slug = group.slugs[tab];

  if (!FILTER_PARAMS.has(group.param)) {
    savedTabs = withSavedTab(savedTabs, app.page, group.param, slug);
    remember(KEY_STORAGE_TABS, JSON.stringify(savedTabs));
  }

  replaceQuery((query) => query.set(group.param, slug));
};

// ! What a filter shows, from the address alone: never kept from one visit to the next.
export const openFilter = <T>(group: FilterGroupType<NoInfer<T>>, values: readonly T[]): T[] => {
  const query = queryParams();

  return filterOfSlugs(group, values, query.has(group.param) ? query.getAll(group.param) : null);
};

export const showFilter = <T>(
  group: FilterGroupType<NoInfer<T>>,
  values: readonly T[],
  shown: readonly T[],
): void => {
  const slugs = slugsOfFilter(group, values, shown);

  replaceQuery((query) => {
    query.delete(group.param);

    for (const slug of slugs ?? []) {
      query.append(group.param, slug);
    }
  });
};

let pendingLogin: string | null = null;

const writeAddress = (mode: HistoryMode): void => {
  const login = isAccountPage(app.page) ? (account(app.selectedAccount)?.login ?? null) : null;

  if ((isAccountPage(app.page) && !login) || pendingLogin !== null) {
    return;
  }

  const path = routePath(app.page, login);

  if (path === location.pathname) {
    return;
  }

  const next = addressOf(path, new URLSearchParams(location.search));

  if (mode === HistoryMode.PUSH) {
    history.pushState(null, "", next);
  } else {
    history.replaceState(null, "", next);
  }

  followBrowserAddress();
};

// ! The hash names a section of a settings page only: elsewhere, or naming no section of the
// page, it is dropped.
const followSection = (): void => {
  const section = location.hash.slice(1);

  if (!section) {
    return;
  }

  if (PAGE_SECTIONS[app.page]?.includes(section)) {
    requestSection(section, false);
  } else {
    replaceSection("");
  }
};

const followAddress = (): void => {
  const route = parseRoute(location.pathname) ?? { page: Page.HOME, login: null };

  app.page = route.page;
  closeSheets();

  if (route.login !== null) {
    const found = app.snapshot?.accounts.find((a) => a.login === route.login);

    if (found) {
      app.selectedAccount = found.id;
    } else if (app.snapshot) {
      app.page = Page.HOME;
    } else {
      pendingLogin = route.login;
    }
  }

  followBrowserAddress();

  if (app.selectedAccount) {
    remember(KEY_STORAGE_ACCOUNT, app.selectedAccount);
  }

  writeAddress(HistoryMode.REPLACE);
  followSection();
};

export const followSnapshotAccounts = (snapshot: SnapshotType): void => {
  if (pendingLogin !== null) {
    const found = snapshot.accounts.find((a) => a.login === pendingLogin);

    pendingLogin = null;

    if (found) {
      app.selectedAccount = found.id;
    } else {
      app.page = Page.HOME;
    }
  }

  if (app.selectedAccount && !snapshot.accounts.some((a) => a.id === app.selectedAccount)) {
    app.selectedAccount = null;

    if (isAccountPage(app.page)) {
      app.page = Page.HOME;
    }
  }

  writeAddress(HistoryMode.REPLACE);
};

export const navigate = (page: Page, accountId?: string): void => {
  const next = isAccountPage(page) && !(accountId ?? app.selectedAccount) ? Page.HOME : page;

  app.page = next;
  app.navDrawer = false;
  closeSheets();

  if (accountId !== undefined) {
    app.selectedAccount = accountId;
    remember(KEY_STORAGE_ACCOUNT, accountId);
  }

  writeAddress(HistoryMode.PUSH);
};

// ! A page opened on one of its tabs, never on the tab it showed last.
export const navigateTab = <T extends string | number>(
  page: Page,
  group: TabGroupType<T>,
  tab: T,
  accountId?: string,
): void => {
  navigate(page, accountId);
  showTab(group, tab);
};

// ! The desktop app's window does not follow the mouse's back and forward buttons everywhere.
const followMouseButtons = (event: MouseEvent): void => {
  if (event.button === MouseButton.BACK) {
    event.preventDefault();
    history.back();
  } else if (event.button === MouseButton.FORWARD) {
    event.preventDefault();
    history.forward();
  }
};

export const startRouting = (): void => {
  const selected = recall(KEY_STORAGE_ACCOUNT);

  savedTabs = readSavedTabs(recall(KEY_STORAGE_TABS));

  if (selected) {
    app.selectedAccount = selected;
  }

  followAddress();

  window.addEventListener("popstate", followAddress);
  window.addEventListener("hashchange", () => {
    followBrowserAddress();
    followSection();
  });

  if (isTauri()) {
    window.addEventListener("mouseup", followMouseButtons);
  }
};
