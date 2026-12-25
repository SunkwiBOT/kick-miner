import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { ChannelPointsSettingsType } from "../bindings/ChannelPointsSettingsType";
import type { FarmRowType } from "../bindings/FarmRowType";
import type { FollowSyncOptionsType } from "../bindings/FollowSyncOptionsType";
import type { FollowSyncSettingsType } from "../bindings/FollowSyncSettingsType";
import type { PredictionSettingsType } from "../bindings/PredictionSettingsType";
import type { StreamerSettingsType } from "../bindings/StreamerSettingsType";
import { sameValue } from "../compare.utils";
import { fromElsewhere } from "../points/follow-sync.utils";
import { VALUE_SWITCHES } from "./predictions.utils";
import { AccountSettingsSection } from "../state/routes.constants";
import { BINARY_NAME } from "../../platform/platform.constants";
import { PLATFORM_SETTINGS_PARTS } from "../../platform/settings-file";

// ! One shape for the export and the import of accounts' settings.
export const SETTINGS_FILE_KIND = `${BINARY_NAME}/account-settings`;
export const SETTINGS_FILE_VERSION = 1;

// ! The core leaves an unset one out of the snapshot; a file writes it as `null`, or a reader could
// not tell « none » from a setting its writer did not know.
const SAID_WHEN_UNSET = ["filter", "min_odds", "loss_limit"] as const;

type FilePredictionsType = Omit<PredictionSettingsType, (typeof SAID_WHEN_UNSET)[number]> & {
  [Key in (typeof SAID_WHEN_UNSET)[number]]?: PredictionSettingsType[Key] | null;
};

type InFileType<T extends { predictions: PredictionSettingsType }> = Omit<T, "predictions"> & {
  predictions: FilePredictionsType;
};

type FileChannelPointsType = Omit<ChannelPointsSettingsType, "streamers" | "follow_sync"> & {
  streamers: InFileType<StreamerSettingsType>[];
  follow_sync: Omit<FollowSyncSettingsType, "options"> & {
    options: InFileType<FollowSyncOptionsType>;
  };
};

type FileSettingsType = Partial<
  Omit<AccountSettingsType, "channel_points"> & { channel_points: FileChannelPointsType }
>;

type SettingsFileEntryType = {
  login: string;
  display_name: string;
  // ! Only the parts chosen for the file, and an older version's file lacks what came since.
  settings: FileSettingsType;
};

export type SettingsFileType = {
  kind: string;
  version: number;
  exported_at: string;
  accounts: SettingsFileEntryType[];
};

// ! Never carried by a file: whether the account runs and the tips it closed, its own state rather
// than a choice, and its proxy, whose address may hold a password and belongs to that account. Nor
// how long it keeps its predictions (`withoutOwnData`): a shorter time erases those it recorded.
const OWN_DATA = ["enabled", "paused_until", "dismissed_notices", "proxy"] as const;

export type SettingsFileKey = Exclude<keyof AccountSettingsType, (typeof OWN_DATA)[number]>;

// ! What a file is made of, as the sections of an account's settings page and in their order; each
// platform says which part each of its settings belongs to.
export const SETTINGS_PARTS = [
  AccountSettingsSection.ACCOUNT,
  AccountSettingsSection.SLOTS,
  AccountSettingsSection.DROPS,
  AccountSettingsSection.POINTS,
  AccountSettingsSection.EXCLUSIONS,
] as const;

export type SettingsPart = (typeof SETTINGS_PARTS)[number];

export enum SettingsFileProblem {
  NOT_JSON = "NOT_JSON",
  NOT_OURS = "NOT_OURS",
  DAMAGED = "DAMAGED",
}

// ! `settings`: what the account holds once imported; `changes`: whether that differs from now.
export type SettingsImportRowType = {
  account: AccountSnapshotType;
  source: string;
  settings: AccountSettingsType;
  changes: boolean;
};

export type SettingsImportPlanType =
  | { problem: SettingsFileProblem }
  | {
      problem: null;
      rows: SettingsImportRowType[];
      skipped: string[];
      parts: SettingsPart[];
    };

// ! Through JSON, not `structuredClone`: an account's settings come as a reactive proxy, which
// cannot be cloned.
export const jsonCopy = <T>(value: T): T => JSON.parse(JSON.stringify(value));

const withoutOwnData = (settings: FileSettingsType): FileSettingsType => {
  const copy = jsonCopy(settings);

  for (const key of OWN_DATA) {
    delete copy[key];
  }

  delete copy.channel_points?.prediction_retention;

  return copy;
};

const FILE_KEYS = Object.keys(PLATFORM_SETTINGS_PARTS) as SettingsFileKey[];

const settingsOf = (
  settings: AccountSettingsType,
  parts: readonly SettingsPart[],
): FileSettingsType => {
  const copy = withoutOwnData(settings);

  for (const key of FILE_KEYS) {
    if (!parts.includes(PLATFORM_SETTINGS_PARTS[key])) {
      delete copy[key];
    }
  }

  const points = copy.channel_points;

  if (points) {
    for (const { predictions } of [...points.streamers, points.follow_sync.options]) {
      for (const key of SAID_WHEN_UNSET) {
        predictions[key] ??= null;
      }
    }
  }

  return copy;
};

const partsIn = (entries: SettingsFileEntryType[]): SettingsPart[] =>
  SETTINGS_PARTS.filter((part) =>
    FILE_KEYS.some(
      (key) =>
        PLATFORM_SETTINGS_PARTS[key] === part &&
        entries.some(({ settings }) => settings[key] !== undefined),
    ),
  );

export const settingsFile = (
  accounts: AccountSnapshotType[],
  parts: readonly SettingsPart[],
  now: Date,
): SettingsFileType => ({
  kind: SETTINGS_FILE_KIND,
  version: SETTINGS_FILE_VERSION,
  exported_at: now.toISOString(),
  accounts: accounts.map((a) => ({
    login: a.login,
    display_name: a.display_name,
    settings: settingsOf(a.settings, parts),
  })),
});

// ! The name the desktop app's save dialog offers too (`save_account_settings_file`).
export const settingsFileName = (now: Date): string =>
  `account-settings-${now.toISOString().slice(0, 10)}.json`;

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null && !Array.isArray(value);

// ! A list the file leaves out is no damage: that setting stays the account's own.
const readable = (part: unknown, list: string): boolean => {
  if (part === undefined) {
    return true;
  }

  const items = isRecord(part) ? (part[list] ?? []) : null;

  return Array.isArray(items) && items.every(isRecord);
};

const isEntry = (value: unknown): value is SettingsFileEntryType =>
  isRecord(value) &&
  typeof value.login === "string" &&
  typeof value.display_name === "string" &&
  isRecord(value.settings) &&
  readable(value.settings.farm, "rows") &&
  readable(value.settings.channel_points, "streamers");

const entriesIn = (file: Record<string, unknown>): SettingsFileEntryType[] | null => {
  const entries: unknown[] = Array.isArray(file.accounts) ? file.accounts : [];

  return entries.length > 0 &&
    entries.every(isEntry) &&
    new Set(entries.map(({ login }) => login)).size === entries.length
    ? entries
    : null;
};

// ! A row the file does not know comes after every one it follows in the account's own list, as the
// core places one it did not store.
const withOwnRows = (own: FarmRowType[], file: FarmRowType[]): FarmRowType[] => {
  const rows = [...file];

  own.forEach((row, index) => {
    if (!rows.some(({ kind }) => kind === row.kind)) {
      const before = own.slice(0, index).map(({ kind }) => kind);

      rows.splice(rows.findLastIndex(({ kind }) => before.includes(kind)) + 1, 0, row);
    }
  });

  return rows;
};

// ! Every version that exports knew the bet condition: without one, a file says there is none. A
// minimum of odds or a loss limit it does not name may be newer than it: the account's own stays.
const complete = <T extends { predictions: PredictionSettingsType }>(
  defaults: T,
  read: Partial<InFileType<T>> | undefined,
): T => {
  const own = jsonCopy(defaults);
  const held: FilePredictionsType | undefined = read?.predictions;
  const said = held && { filter: null, ...held };
  const predictions: FilePredictionsType = { ...own.predictions, ...said };

  // ! A file that names a value and not its switch says it is on.
  for (const key of SAID_WHEN_UNSET) {
    const enabled = VALUE_SWITCHES[key];

    if (said && key in said && !(enabled in said)) {
      predictions[enabled] = undefined;
    }
  }

  return {
    ...own,
    ...read,
    predictions: {
      ...predictions,
      filter: predictions.filter ?? undefined,
      min_odds: predictions.min_odds ?? undefined,
      loss_limit: predictions.loss_limit ?? undefined,
    },
  };
};

// ! What a file does not hold, a part left out or a setting added since, stays the account's own.
const imported = (
  account: AccountSnapshotType,
  entry: SettingsFileEntryType,
  newStreamer: StreamerSettingsType,
): AccountSettingsType => {
  const own = jsonCopy(account.settings);
  const file = withoutOwnData(entry.settings);
  const read: Partial<FileChannelPointsType> = file.channel_points ?? {};
  const points = {
    ...own.channel_points,
    ...read,
    streamers: (read.streamers ?? own.channel_points.streamers).map((streamer) =>
      complete(
        own.channel_points.streamers.find(({ login }) => login === streamer.login) ?? newStreamer,
        streamer,
      ),
    ),
    follow_sync: {
      ...own.channel_points.follow_sync,
      ...read.follow_sync,
      options: complete(own.channel_points.follow_sync.options, read.follow_sync?.options),
    },
  };
  const farm = {
    ...own.farm,
    ...file.farm,
    masters: { ...own.farm.masters, ...file.farm?.masters },
    rows: withOwnRows(own.farm.rows, file.farm?.rows ?? []),
  };

  return { ...own, ...file, channel_points: points, farm };
};

const sameSettings = (a: AccountSettingsType, b: AccountSettingsType): boolean => {
  const [left, right] = [jsonCopy(a), jsonCopy(b)];

  fromElsewhere(left);
  fromElsewhere(right);

  return sameValue(left, right);
};

// ! One account in the file goes to every target; several go each to the target of its login.
export const planSettingsImport = (
  text: string,
  targets: AccountSnapshotType[],
  // ! What an older file does not say of a channel the account does not list yet: the core's own.
  newStreamer: StreamerSettingsType,
): SettingsImportPlanType => {
  let parsed: unknown;

  try {
    parsed = JSON.parse(text);
  } catch (e: unknown) {
    return { problem: SettingsFileProblem.NOT_JSON };
  }

  if (
    !isRecord(parsed) ||
    parsed.kind !== SETTINGS_FILE_KIND ||
    parsed.version !== SETTINGS_FILE_VERSION
  ) {
    return { problem: SettingsFileProblem.NOT_OURS };
  }

  const entries = entriesIn(parsed);

  if (!entries) {
    return { problem: SettingsFileProblem.DAMAGED };
  }

  const pairs =
    entries.length === 1
      ? targets.map((account) => ({ account, entry: entries[0] }))
      : entries.flatMap((entry) => {
          const account = targets.find((a) => a.login === entry.login);

          return account ? [{ account, entry }] : [];
        });

  return {
    problem: null,
    parts: partsIn(entries),
    rows: pairs.map(({ account, entry }) => {
      const settings = imported(account, entry, newStreamer);

      if (entry.settings.channel_points) {
        fromElsewhere(settings);
      }

      return {
        account,
        source: entry.display_name,
        settings,
        changes: !sameSettings(account.settings, settings),
      };
    }),
    skipped:
      entries.length === 1
        ? []
        : entries
            .filter((entry) => !targets.some((a) => a.login === entry.login))
            .map((entry) => entry.display_name),
  };
};
