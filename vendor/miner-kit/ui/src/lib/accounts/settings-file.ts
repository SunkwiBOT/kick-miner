import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { sameValue } from "../compare.utils";
import { fromElsewhere } from "../points/follow-sync.utils";
import { BINARY_NAME } from "../../platform/platform.constants";

// ! One shape for the export and the import of accounts' settings.
export const SETTINGS_FILE_KIND = `${BINARY_NAME}/account-settings`;
export const SETTINGS_FILE_VERSION = 1;

type SettingsFileEntryType = {
  login: string;
  display_name: string;
  settings: AccountSettingsType;
};

export type SettingsFileType = {
  kind: string;
  version: number;
  exported_at: string;
  accounts: SettingsFileEntryType[];
};

export enum SettingsFileProblem {
  NOT_JSON = "NOT_JSON",
  NOT_OURS = "NOT_OURS",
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
  | { problem: null; rows: SettingsImportRowType[]; skipped: string[] };

// ! Through JSON, not `structuredClone`: an account's settings come as a reactive proxy, which
// cannot be cloned.
const jsonCopy = <T>(value: T): T => JSON.parse(JSON.stringify(value));

// ! Never carried by a file: whether the account runs and the tips it closed, its own state rather
// than a choice, and its proxy, whose address may hold a password and belongs to that account.
const withoutOwnData = (settings: AccountSettingsType): Partial<AccountSettingsType> => {
  const copy: Partial<AccountSettingsType> = jsonCopy(settings);

  delete copy.enabled;
  delete copy.paused_until;
  delete copy.dismissed_notices;
  delete copy.proxy;

  return copy;
};

export const settingsFile = (accounts: AccountSnapshotType[], now: Date): SettingsFileType => ({
  kind: SETTINGS_FILE_KIND,
  version: SETTINGS_FILE_VERSION,
  exported_at: now.toISOString(),
  accounts: accounts.map((a) => ({
    login: a.login,
    display_name: a.display_name,
    settings: withoutOwnData(a.settings) as AccountSettingsType,
  })),
});

// ! The name the desktop app's save dialog offers too (`save_account_settings_file`).
export const settingsFileName = (now: Date): string =>
  `account-settings-${now.toISOString().slice(0, 10)}.json`;

const isSettingsFile = (value: unknown): value is SettingsFileType =>
  typeof value === "object" &&
  value !== null &&
  Reflect.get(value, "kind") === SETTINGS_FILE_KIND &&
  Reflect.get(value, "version") === SETTINGS_FILE_VERSION &&
  Array.isArray(Reflect.get(value, "accounts")) &&
  (Reflect.get(value, "accounts") as unknown[]).length > 0;

// ! A file from an older version lacks the settings added since: the account keeps its own there.
const imported = (
  account: AccountSnapshotType,
  entry: SettingsFileEntryType,
): AccountSettingsType => {
  const own = jsonCopy(account.settings);
  const file = withoutOwnData(entry.settings);
  const points = { ...own.channel_points, ...file.channel_points };

  return { ...own, ...file, channel_points: points };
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
): SettingsImportPlanType => {
  let parsed: unknown;

  try {
    parsed = JSON.parse(text);
  } catch (e: unknown) {
    return { problem: SettingsFileProblem.NOT_JSON };
  }

  if (!isSettingsFile(parsed)) {
    return { problem: SettingsFileProblem.NOT_OURS };
  }

  const entries = parsed.accounts;
  const pairs =
    entries.length === 1
      ? targets.map((account) => ({ account, entry: entries[0] }))
      : entries.flatMap((entry) => {
          const account = targets.find((a) => a.login === entry.login);

          return account ? [{ account, entry }] : [];
        });

  return {
    problem: null,
    rows: pairs.map(({ account, entry }) => {
      const settings = imported(account, entry);

      fromElsewhere(settings);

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
