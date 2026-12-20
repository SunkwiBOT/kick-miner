import { basePathOf } from "../api/http.utils";
import { APP_PARAMS } from "./routes.constants";
import { ACCOUNT_PAGES, ACCOUNT_PATH, Page, PAGE_PATHS } from "./state.constants";

export type RouteType = { page: Page; login: string | null };

// ! Without its trailing `/`, so a route path appends to it as is. Neither a DOM nor a Vite env
// exists under `bun:test`: no prefix there, since nothing reaches a real browser route.
export const BASE_PATH =
  typeof location === "undefined"
    ? ""
    : basePathOf(
        location.href,
        document.querySelector("base")?.getAttribute("href") ?? null,
        import.meta.env.BASE_URL,
      ).slice(0, -1);

// ! Home stays `<base>/`, never the bare prefix: the server's relative `<base>` (`assets.rs`)
// counts the directories of the address it is asked for, a trailing `/` included.
const withBase = (path: string): string => `${BASE_PATH}${path}`;

const withoutBase = (pathname: string): string => {
  if (!BASE_PATH) {
    return pathname;
  }

  if (pathname === BASE_PATH) {
    return "/";
  }

  return pathname.startsWith(`${BASE_PATH}/`) ? pathname.slice(BASE_PATH.length) : pathname;
};

// ! A new page's address: its path with the app's own parameters of the current query, never
// another page's tabs, filters or section.
export const addressOf = (path: string, query: URLSearchParams): string => {
  const kept = new URLSearchParams();

  for (const param of APP_PARAMS) {
    for (const value of query.getAll(param)) {
      kept.append(param, value);
    }
  }

  const text = kept.toString();

  return text ? `${path}?${text}` : path;
};

export const routePath = (page: Page, login: string | null): string => {
  if (!ACCOUNT_PAGES.has(page)) {
    return withBase(PAGE_PATHS[page]);
  }

  return withBase(`${ACCOUNT_PATH}/${encodeURIComponent(login ?? "")}${PAGE_PATHS[page]}`);
};

// ! An address as the routes name it: no base path, no trailing `/` but Home's.
export const routeOf = (path: string): string => {
  const withoutPrefix = withoutBase(path);

  return withoutPrefix.length > 1 ? withoutPrefix.replace(/\/+$/, "") : withoutPrefix;
};

export const routeAccount = <T extends { login: string }>(
  accounts: readonly T[],
  login: string,
): T | undefined => accounts.find((account) => account.login.toLowerCase() === login);

export const parseRoute = (path: string): RouteType | null => {
  const clean = routeOf(path);
  const prefix = `${ACCOUNT_PATH}/`;

  if (!clean.startsWith(prefix)) {
    const page = Object.values(Page).find(
      (candidate) => !ACCOUNT_PAGES.has(candidate) && PAGE_PATHS[candidate] === clean,
    );

    return page ? { page, login: null } : null;
  }

  const [encoded = "", ...rest] = clean.slice(prefix.length).split("/");
  let login: string;

  try {
    login = decodeURIComponent(encoded).toLowerCase();
  } catch (e: unknown) {
    return null;
  }

  const tail = rest.length > 0 ? `/${rest.join("/")}` : "";
  const page = [...ACCOUNT_PAGES].find((candidate) => PAGE_PATHS[candidate] === tail);

  return login && page ? { page, login } : null;
};
