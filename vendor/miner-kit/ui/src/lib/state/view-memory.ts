import { fetchViewState, updateViewState } from "../api/client";
import { logWarning } from "../errors/log.utils";
import type { Page } from "./state.constants";

export type ViewType = Record<string, string[]>;

export const SECTION_ENTRY = "section";

// ! A burst of changes (a search typed, a page scrolled through its sections) is one write.
const SAVE_DELAY_MS = 600;

const views = new Map<string, ViewType>();
const changed = new Set<string>();
let loaded = false;
let loading = false;
let timer: ReturnType<typeof setTimeout> | undefined;

export const viewName = (page: Page, accountId: string | null = null): string =>
  accountId ? `${page}/${accountId}` : page;

const viewText = (view: ViewType | undefined): string =>
  JSON.stringify(Object.entries(view ?? {}).sort(([a], [b]) => a.localeCompare(b)));

export const storedView = (name: string): ViewType => views.get(name) ?? {};

const save = async (): Promise<void> => {
  clearTimeout(timer);
  timer = undefined;

  if (!loaded || changed.size === 0) {
    return;
  }

  const names = [...changed];

  changed.clear();

  try {
    await updateViewState({
      views: Object.fromEntries(names.map((name) => [name, views.get(name) ?? null])),
    });
  } catch (e: unknown) {
    // ! Sent again with the next change: a page left as it was is no reason to retry alone.
    for (const name of names) {
      changed.add(name);
    }

    logWarning("the pages' views could not be kept", e);
  }
};

export const keepView = (name: string, view: ViewType): void => {
  if (viewText(views.get(name)) === viewText(view)) {
    return;
  }

  if (Object.keys(view).length === 0) {
    views.delete(name);
  } else {
    views.set(name, view);
  }

  changed.add(name);

  if (loaded) {
    clearTimeout(timer);
    timer = setTimeout(() => void save(), SAVE_DELAY_MS);
  }
};

// ! Read once the vault is open (a view names accounts). A view changed before the store answers
// keeps that change; `moved` brings what an older version kept in this browser alone.
export const loadViewMemory = async (
  moved: () => Map<string, ViewType>,
  onload: () => void,
): Promise<void> => {
  if (loaded || loading) {
    return;
  }

  loading = true;

  try {
    const state = await fetchViewState();

    for (const [name, view] of Object.entries(state.views)) {
      if (!changed.has(name)) {
        views.set(name, view);
      }
    }

    for (const [name, view] of moved()) {
      if (!views.has(name) && !changed.has(name)) {
        views.set(name, view);
        changed.add(name);
      }
    }

    loaded = true;
    onload();
    await save();
  } catch (e: unknown) {
    logWarning("the pages' views could not be read", e);
  } finally {
    loading = false;
  }
};

export const forgetViewMemory = (): void => {
  clearTimeout(timer);
  timer = undefined;
  views.clear();
  changed.clear();
  loaded = false;
};

// ! A page closed or reloaded right after a change still keeps it.
export const flushViewMemory = (): void => {
  if (timer !== undefined) {
    void save();
  }
};
