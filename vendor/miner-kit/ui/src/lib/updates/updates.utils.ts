import { REPO_URL } from "../../platform/platform.constants";
import type { BinaryAssetType } from "../bindings/BinaryAssetType";
import { locale } from "../i18n/i18n.svelte";
import { numberFormat } from "../intl.utils";
import {
  BINARY_PATH,
  BINARY_SERVICE,
  BYTES_PER_MEGABYTE,
  MEGABYTE_UNIT,
} from "./updates.constants";
import { BrowserPermission } from "../notifications/browser-notifications.constants";

type UpdateBannerInputType = {
  desktop: boolean;
  permission: BrowserPermission | null;
  enabled: boolean;
  dismissed: boolean;
};

// ! Only a browser still undecided is asked: a blocked one needs its site settings, the Settings page says so.
export const updateBannerShown = ({
  desktop,
  permission,
  enabled,
  dismissed,
}: UpdateBannerInputType): boolean =>
  !desktop && enabled && !dismissed && permission === BrowserPermission.DEFAULT;

export const megabytes = (bytes: number): string =>
  numberFormat(locale.current, {
    style: "unit",
    unit: MEGABYTE_UNIT,
    maximumFractionDigits: 1,
  }).format(bytes / BYTES_PER_MEGABYTE);

// ! The exact file for this server's own processor (`binary_asset` in the snapshot), of
// the offered version: a beta is never on the latest release.
export const binaryUpdateCommands = (asset: BinaryAssetType, version: string): string[] => [
  `curl -LO ${REPO_URL}/releases/download/v${version}/${asset.prefix}${asset.arch}`,
  `sudo install -m 755 ${asset.prefix}${asset.arch} ${BINARY_PATH}`,
  `sudo systemctl restart ${BINARY_SERVICE}`,
];
