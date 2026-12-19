import type { RouteParam } from "./routes.constants";
import { Page } from "./state.constants";

// ! A row of tabs or filters (a page's tabs, a view, a zoom, a sort, a status…) is one named
// query parameter of the address, its value the slug of the tab shown:
// `?tab=inventory&inventory=claimable`. Each row writes its own parameter only.
export type TabGroupType<T extends string | number> = {
  param: RouteParam;
  slugs: Record<T, string>;
};

// ! A filter of several values (accounts, levels, types…) is one repeated query parameter listing
// the slugs it shows: `?level=error&level=warn`. Absent, it shows them all; present with no known
// slug (`?level=`), none.
export type FilterGroupType<T> = { param: RouteParam; slug: (value: T) => string };

export const filterOfSlugs = <T>(
  group: FilterGroupType<T>,
  values: readonly T[],
  slugs: string[] | null,
): T[] => (slugs ? values.filter((value) => slugs.includes(group.slug(value))) : [...values]);

export const slugsOfFilter = <T>(
  group: FilterGroupType<T>,
  values: readonly T[],
  shown: readonly T[],
): string[] | null => {
  const kept = values.filter((value) => shown.includes(value));

  if (kept.length === values.length) {
    return null;
  }

  return kept.length ? kept.map(group.slug) : [""];
};

// ! The slug each row showed last, per page and parameter, used when the address names none.
export type SavedTabsType = Partial<Record<Page, Partial<Record<RouteParam, string>>>>;

const PAGES: readonly Page[] = Object.values(Page);

export const tabOfSlug = <T extends string | number>(
  group: TabGroupType<T>,
  tabs: readonly T[],
  slug: string | null | undefined,
): T | undefined => (slug ? tabs.find((tab) => group.slugs[tab] === slug) : undefined);

const isSlugRecord = (value: unknown): value is Partial<Record<RouteParam, string>> =>
  typeof value === "object" &&
  value !== null &&
  !Array.isArray(value) &&
  Object.values(value).every((slug) => typeof slug === "string" && slug !== "");

export const readSavedTabs = (raw: string | null): SavedTabsType => {
  let parsed: unknown;

  try {
    parsed = JSON.parse(raw ?? "{}");
  } catch (e: unknown) {
    return {};
  }

  if (typeof parsed !== "object" || parsed === null || Array.isArray(parsed)) {
    return {};
  }

  const saved: SavedTabsType = {};

  for (const page of PAGES) {
    const rows: unknown = Reflect.get(parsed, page);

    if (isSlugRecord(rows)) {
      saved[page] = rows;
    }
  }

  return saved;
};

export const withSavedTab = (
  saved: SavedTabsType,
  page: Page,
  param: RouteParam,
  slug: string,
): SavedTabsType => ({ ...saved, [page]: { ...saved[page], [param]: slug } });
