import type { PredictionSettingsType } from "../bindings/PredictionSettingsType";
import { sendCommand } from "../api/client";
import { PLATFORM_FARM_ROWS } from "../../platform/farm";
import { followPinnedOnly, pinnedOnlyChanged } from "../accounts/farm.utils";
import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import { CommandName } from "../bindings/CommandName";
import type { FarmRowKind } from "../bindings/FarmRowKind";
import type { SnapshotType } from "../bindings/SnapshotType";
import { t } from "../i18n/i18n.svelte";
import { app } from "./app.svelte";
import { refresh, reportFailure, run } from "./session";
import { SETTINGS_SAVE_DELAY_MS, SETTINGS_SETTLE_MS } from "./state.constants";

type PendingSaveType = {
  settings: AccountSettingsType;
  setAside: FarmRowKind[];
  // ! « Only my pinned campaigns » chosen or left goes alone, before what follows it: in one save
  // with a row changed after it, the core would undo that row.
  steps: { settings: AccountSettingsType; version: number }[];
  timer: ReturnType<typeof setTimeout> | null;
  saving: boolean;
  version: number;
  saved: number;
  waiters: ((saved: boolean) => void)[];
};

const pendingSettings = new Map<string, PendingSaveType>();

// ! Only their own commands change these (`PAUSE_ACCOUNT`, `DISMISS_NOTICE`): a save never sends
// them, and a draft waiting to be saved shows the snapshot's.
type ServerOwnedType = Pick<AccountSettingsType, "paused_until" | "dismissed_notices">;

const serverOwned = (settings: AccountSettingsType): ServerOwnedType => ({
  paused_until: settings.paused_until,
  dismissed_notices: settings.dismissed_notices,
});

// ! The core keeps a limit a write does not name: without one here, it is said to be removed.
const withLimitSaid = <T extends { predictions: PredictionSettingsType }>(options: T): T => ({
  ...options,
  predictions: { ...options.predictions, loss_limit: options.predictions.loss_limit ?? null },
});

const withoutServerOwned = (settings: AccountSettingsType): AccountSettingsType => {
  const { channel_points: points } = settings;
  const rest = {
    ...settings,
    channel_points: {
      ...points,
      streamers: points.streamers.map(withLimitSaid),
      follow_sync: { ...points.follow_sync, options: withLimitSaid(points.follow_sync.options) },
    },
  };

  delete rest.paused_until;
  delete rest.dismissed_notices;

  return rest;
};

export const settingsPending = (): boolean => pendingSettings.size > 0;

// ! A saved state stays on screen a moment: a snapshot sent before the core applied it must not flip the control back.
const finishSave = (accountId: string, entry: PendingSaveType, saved: boolean): void => {
  const waiters = entry.waiters;

  entry.waiters = [];

  if (entry.timer) {
    clearTimeout(entry.timer);
    entry.timer = null;
  }

  if (saved) {
    const version = entry.version;

    entry.timer = setTimeout(() => {
      if (pendingSettings.get(accountId) === entry && entry.version === version) {
        pendingSettings.delete(accountId);
      }
    }, SETTINGS_SETTLE_MS);
  } else {
    pendingSettings.delete(accountId);
  }

  for (const resolve of waiters) {
    resolve(saved);
  }
};

const flushSettings = async (accountId: string): Promise<void> => {
  const entry = pendingSettings.get(accountId);

  if (!entry || entry.saving) {
    return;
  }

  entry.saving = true;

  const { settings, version: sent } = entry.steps.shift() ?? entry;

  try {
    await sendCommand({
      command: CommandName.SET_ACCOUNT_SETTINGS,
      account_id: accountId,
      settings: withoutServerOwned(settings),
    });
    entry.saving = false;
    entry.saved = sent;

    if (entry.version !== sent) {
      if (entry.timer) {
        clearTimeout(entry.timer);
        entry.timer = null;
      }

      await flushSettings(accountId);
    } else {
      finishSave(accountId, entry, true);
    }
  } catch (e: unknown) {
    finishSave(accountId, entry, false);

    if (reportFailure(e)) {
      await refresh();
    }
  }
};

export const forgetSavedSettings = (accountId: string): boolean => {
  const entry = pendingSettings.get(accountId);

  if (!entry || entry.saving || entry.version !== entry.saved) {
    return false;
  }

  clearTimeout(entry.timer ?? undefined);

  pendingSettings.delete(accountId);

  return true;
};

export const updateAccountSettings = (
  accountId: string,
  mutate: (settings: AccountSettingsType) => void,
): Promise<boolean> => {
  const target = app.snapshot?.accounts.find((a) => a.id === accountId);

  if (!target) {
    return Promise.resolve(false);
  }

  const settings = $state.snapshot(target.settings);

  mutate(settings);

  const before = target.settings.farm;
  const setAside = followPinnedOnly(
    before,
    settings.farm,
    target.farm_rows_set_aside,
    PLATFORM_FARM_ROWS,
  );
  const alone = pinnedOnlyChanged(before, settings.farm);

  target.settings = settings;
  target.farm_rows_set_aside = setAside;

  const entry = pendingSettings.get(accountId) ?? {
    settings,
    setAside,
    steps: [],
    timer: null,
    saving: false,
    version: 0,
    saved: 0,
    waiters: [],
  };

  entry.settings = settings;
  entry.setAside = setAside;
  entry.version += 1;
  pendingSettings.set(accountId, entry);

  clearTimeout(entry.timer ?? undefined);

  if (alone) {
    entry.steps.push({ settings, version: entry.version });
  }

  entry.timer = setTimeout(
    () => {
      entry.timer = null;
      void flushSettings(accountId);
    },
    alone ? 0 : SETTINGS_SAVE_DELAY_MS,
  );

  return new Promise((resolve) => entry.waiters.push(resolve));
};

export const settleSettings = async (accountId: string): Promise<void> => {
  const entry = pendingSettings.get(accountId);

  if (!entry || (entry.version === entry.saved && !entry.saving)) {
    return;
  }

  if (entry.timer) {
    clearTimeout(entry.timer);
    entry.timer = null;
  }

  const saved = new Promise((resolve) => entry.waiters.push(resolve));

  void flushSettings(accountId);
  await saved;
};

export const keepPendingSettings = (snapshot: SnapshotType): void => {
  for (const item of snapshot.accounts) {
    const entry = pendingSettings.get(item.id);

    if (entry) {
      item.settings = { ...entry.settings, ...serverOwned(item.settings) };
      item.farm_rows_set_aside = entry.setAside;
    }
  }
};

export const saveAccountSettings = (
  id: string,
  settings: AccountSettingsType,
  success: string | undefined = t.common_saved(),
): Promise<boolean> => {
  return run(
    {
      command: CommandName.SET_ACCOUNT_SETTINGS,
      account_id: id,
      settings: withoutServerOwned(settings),
    },
    success,
  );
};
