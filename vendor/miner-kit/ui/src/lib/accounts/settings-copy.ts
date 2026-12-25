import { copyFarmSettings } from "../../platform/farm";
import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { fromElsewhere } from "../points/follow-sync.utils";
import { jsonCopy } from "./settings-file";
import { allSettingsCopied, changeAccounts, settingsCopied } from "../state/bulk.svelte";
import { accountPerson } from "../text.utils";

export type SettingsCopyType = { drops: boolean; points: boolean };

export const EVERY_SETTING: SettingsCopyType = { drops: true, points: true };

export const nothingCopied = ({ drops, points }: SettingsCopyType): boolean => !drops && !points;

export const copySettings = (
  source: AccountSnapshotType,
  targets: AccountSnapshotType[],
  { drops, points }: SettingsCopyType,
): Promise<void> => {
  const copied = jsonCopy(source.settings);

  const take = (settings: AccountSettingsType): void => {
    if (drops) {
      copyFarmSettings(settings, copied);
    }

    if (points) {
      // ! The target keeps its predictions as long as before: a shorter time would erase some.
      settings.channel_points = {
        ...structuredClone(copied.channel_points),
        prediction_retention: settings.channel_points.prediction_retention,
      };
      fromElsewhere(settings);
    }
  };

  return changeAccounts(
    targets.map(({ id }) => id),
    drops && points
      ? allSettingsCopied(accountPerson(source))
      : settingsCopied(drops, accountPerson(source)),
    take,
  );
};
