import { sendCommand } from "../api/client";
import { isTauri } from "../api/tauri";
import { ClockFormat } from "../bindings/ClockFormat";
import { CommandName } from "../bindings/CommandName";
import { DateFormat } from "../bindings/DateFormat";
import type { GlobalSettingsType } from "../bindings/GlobalSettingsType";
import type { SnapshotType } from "../bindings/SnapshotType";
import { applyLanguage, t } from "../i18n/i18n.svelte";
import { applyTimePreferences } from "../time/time.svelte";
import { app } from "./app.svelte";
import { applyInterfaceScale } from "./interface-scale";
import { reportFailure, run } from "./session";
import { ToastKind } from "./state.constants";
import { KEY_STORAGE_PREFERENCES } from "./storage.constants";
import { recall, remember } from "./storage.utils";
import { toast } from "./toasts";

type PreferencesType = { language?: string; interface_scale?: number };

type ViewerPreferencesType = Partial<
  Pick<GlobalSettingsType, "language" | "time_zone" | "date_format" | "clock_format">
>;

const pending: PreferencesType = {};

let serverPreferences: ViewerPreferencesType = {};

export const perViewer = (): boolean => !isTauri();

// ! The language the miner sends its notifications in when they follow the app: the server's
// own setting where each viewer keeps their own app language, `AUTO` included.
export const notificationAppLanguage = (draft: GlobalSettingsType): string =>
  perViewer() ? (serverPreferences.language ?? draft.language) : draft.language;

const isChoice = (choices: Record<string, string>, value: string | undefined): boolean =>
  value === undefined || Object.values(choices).includes(value);

const viewerPreferences = (): ViewerPreferencesType => {
  try {
    const saved = JSON.parse(recall(KEY_STORAGE_PREFERENCES) ?? "{}") as ViewerPreferencesType;

    if (!isChoice(DateFormat, saved.date_format)) {
      delete saved.date_format;
    }

    if (!isChoice(ClockFormat, saved.clock_format)) {
      delete saved.clock_format;
    }

    return saved;
  } catch (e: unknown) {
    return {};
  }
};

const pickViewer = (settings: GlobalSettingsType): ViewerPreferencesType => ({
  language: settings.language,
  time_zone: settings.time_zone,
  date_format: settings.date_format,
  clock_format: settings.clock_format,
});

const switchLanguage = (preference: string): void => {
  void applyLanguage(preference).then((shown) => {
    if (!shown) {
      toast(ToastKind.ERROR, t.action_failed(), { description: t.language_load_failed() });
    }
  });
};

export const preferencesPending = (): boolean =>
  pending.language !== undefined || pending.interface_scale !== undefined;

export const keepPendingPreferences = (snapshot: SnapshotType): void => {
  if (perViewer()) {
    serverPreferences = pickViewer(snapshot.settings);
    Object.assign(snapshot.settings, viewerPreferences());
  }

  if (pending.language !== undefined) {
    if (snapshot.settings.language === pending.language) {
      delete pending.language;
    } else {
      snapshot.settings.language = pending.language;
    }
  }

  if (pending.interface_scale !== undefined) {
    if (snapshot.settings.interface_scale === pending.interface_scale) {
      delete pending.interface_scale;
    } else {
      snapshot.settings.interface_scale = pending.interface_scale;
    }
  }
};

export const showPreferences = (settings: GlobalSettingsType): void => {
  switchLanguage(settings.language);
  applyTimePreferences(settings);
  applyInterfaceScale(settings.interface_scale);
};

export const saveGlobalSettings = (settings: GlobalSettingsType): Promise<boolean> => {
  if (!perViewer()) {
    return run({ command: CommandName.SET_GLOBAL_SETTINGS, settings }, t.common_saved());
  }

  remember(KEY_STORAGE_PREFERENCES, JSON.stringify(pickViewer(settings)));
  showPreferences(settings);

  if (app.snapshot) {
    app.snapshot.settings = settings;
  }

  return run(
    { command: CommandName.SET_GLOBAL_SETTINGS, settings: { ...settings, ...serverPreferences } },
    t.common_saved(),
  );
};

export const setPreference = async (change: PreferencesType): Promise<void> => {
  if (!app.snapshot) {
    return;
  }

  const settings = { ...$state.snapshot(app.snapshot.settings), ...change };

  if (perViewer()) {
    remember(KEY_STORAGE_PREFERENCES, JSON.stringify({ ...viewerPreferences(), ...change }));

    if (change.language !== undefined) {
      switchLanguage(change.language);
    }

    app.snapshot.settings = settings;

    return;
  }

  if (change.language !== undefined) {
    pending.language = change.language;
    switchLanguage(change.language);
  }

  if (change.interface_scale !== undefined) {
    pending.interface_scale = change.interface_scale;
    applyInterfaceScale(change.interface_scale);
  }

  app.snapshot.settings = settings;

  try {
    await sendCommand({ command: CommandName.SET_GLOBAL_SETTINGS, settings });
  } catch (e: unknown) {
    delete pending.language;
    delete pending.interface_scale;
    reportFailure(e);
  }
};
