import { isTauri } from "../api/tauri";
import type { SnapshotType } from "../bindings/SnapshotType";
import { account, app } from "./app.svelte";
import {
  followAddressWrites,
  followBrowserAddress,
  queryParams,
  replaceQuery,
  replaceSection,
  requestSection,
} from "./address.svelte";
import {
  ACCOUNT_VIEW_PARAMS,
  APP_PARAMS,
  LIST_PARAMS,
  PAGE_SECTIONS,
  RouteParam,
} from "./routes.constants";
import { addressOf, parseRoute, routeAccount, routePath } from "./routes.utils";
import { ACCOUNT_PAGES, HistoryMode, MouseButton, Page } from "./state.constants";
import { closeSheets } from "./sheets";
import { KEY_STORAGE_ACCOUNT } from "./storage.constants";
import { recall, remember } from "./storage.utils";
import { filterOfSlugs, slugsOfFilter, tabOfSlug } from "./tabs.utils";
import type { FilterGroupType, TabGroupType } from "./tabs.utils";
import {
  flushViewMemory,
  keepView,
  loadViewMemory,
  SECTION_ENTRY,
  storedView,
  viewName,
  type ViewType,
} from "./view-memory";
import { movedViews } from "./view-migration";

export const isAccountPage = (page: Page): boolean => ACCOUNT_PAGES.has(page);

// ! What the page shows comes from its address alone; the address gets the page's kept view on
// arrival (`arriveView`).
export const openTab = <T extends string | number>(
  group: TabGroupType<T>,
  tabs: readonly T[],
  fallback: T,
): T => tabOfSlug(group, tabs, queryParams().get(group.param)) ?? fallback;

export const showTab = <T extends string | number>(group: TabGroupType<T>, tab: T): void => {
  const slug = group.slugs[tab];

  replaceQuery((query) => {
    if (LIST_PARAMS.has(group.param) && query.get(group.param) !== slug) {
      query.delete(RouteParam.SEARCH);
    }

    query.set(group.param, slug);
  });
};

export const openSearch = (): string => queryParams().get(RouteParam.SEARCH) ?? "";

export const showSearch = (text: string): void =>
  replaceQuery((query) => {
    if (text) {
      query.set(RouteParam.SEARCH, text);
    } else {
      query.delete(RouteParam.SEARCH);
    }
  });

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

const viewAccount = (): string | null => (isAccountPage(app.page) ? app.selectedAccount : null);

const addressView = (): ViewType => {
  const query = new URLSearchParams(location.search);
  const view: ViewType = {};

  for (const param of new Set(query.keys())) {
    if (param !== RouteParam.SEARCH && !APP_PARAMS.includes(param)) {
      view[param] = query.getAll(param);
    }
  }

  const section = location.hash.slice(1);

  if (section && PAGE_SECTIONS[app.page]?.includes(section)) {
    view[SECTION_ENTRY] = [section];
  }

  return view;
};

const rememberView = (): void => {
  if (pendingLogin !== null) {
    return;
  }

  const own: ViewType = {};
  const perAccount: ViewType = {};

  for (const [param, values] of Object.entries(addressView())) {
    (ACCOUNT_VIEW_PARAMS.has(param) ? perAccount : own)[param] = values;
  }

  const accountId = viewAccount();

  keepView(viewName(app.page), own);

  if (accountId) {
    keepView(viewName(app.page, accountId), perAccount);
  }
};

// ! A page reached with nothing of its own in its address (from the menu, another page's link)
// shows how it was left, written in the address; one reached with some (a shared link, a reload,
// back or forward) shows those, and keeps them as its view.
const arriveView = (): void => {
  if (pendingLogin !== null) {
    return;
  }

  if (Object.keys(addressView()).length > 0) {
    rememberView();

    return;
  }

  const accountId = viewAccount();
  const { [SECTION_ENTRY]: section = [], ...params } = {
    ...storedView(viewName(app.page)),
    ...(accountId ? storedView(viewName(app.page, accountId)) : {}),
  };

  if (Object.keys(params).length > 0) {
    replaceQuery((query) => {
      for (const [param, values] of Object.entries(params)) {
        query.delete(param);

        for (const value of values) {
          query.append(param, value);
        }
      }
    });
  }

  const [shown] = section;

  if (shown && PAGE_SECTIONS[app.page]?.includes(shown)) {
    replaceSection(shown);
    requestSection(shown, false);
  }
};

// ! Once the vault is open: the views name accounts.
export const followViewMemory = (): void => void loadViewMemory(movedViews, arriveView);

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
  arriveView();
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
    const found = app.snapshot ? routeAccount(app.snapshot.accounts, route.login) : undefined;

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
  arriveView();
};

export const followSnapshotAccounts = (snapshot: SnapshotType): void => {
  const waited = pendingLogin !== null;

  if (pendingLogin !== null) {
    const found = routeAccount(snapshot.accounts, pendingLogin);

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

  if (waited) {
    arriveView();
  }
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

// ! A reload starts every list unsearched: the search text lives in the address only for the
// visit it was typed in.
const dropReloadedSearch = (): void => {
  const reloaded = performance
    .getEntriesByType("navigation")
    .some((entry) => "type" in entry && entry.type === "reload");
  const url = new URL(location.href);

  if (reloaded && url.searchParams.has(RouteParam.SEARCH)) {
    url.searchParams.delete(RouteParam.SEARCH);
    history.replaceState(history.state, "", url);
  }
};

export const startRouting = (): void => {
  const selected = recall(KEY_STORAGE_ACCOUNT);

  if (selected) {
    app.selectedAccount = selected;
  }

  dropReloadedSearch();
  followAddressWrites(rememberView);
  followAddress();
  window.addEventListener("pagehide", flushViewMemory);

  window.addEventListener("popstate", followAddress);
  window.addEventListener("hashchange", () => {
    followBrowserAddress();
    followSection();
  });

  if (isTauri()) {
    window.addEventListener("mouseup", followMouseButtons);
  }
};
