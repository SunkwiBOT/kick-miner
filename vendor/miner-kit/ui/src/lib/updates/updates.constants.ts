import { BINARY_NAME } from "../../platform/platform.constants";
import { InstallKind } from "../bindings/InstallKind";

export enum UpdateCheck {
  IDLE = "IDLE",
  CHECKING = "CHECKING",
  CURRENT = "CURRENT",
  AVAILABLE = "AVAILABLE",
  FAILED = "FAILED",
}

export enum UpdateStage {
  IDLE = "IDLE",
  DOWNLOADING = "DOWNLOADING",
  INSTALLING = "INSTALLING",
}

export const UPDATE_TOAST_KEY = "update";

export const UPDATE_NOTIFICATION_TAG = "update-available";

export enum UpdatePath {
  IN_APP = "IN_APP",
  IN_APP_PACKAGE = "IN_APP_PACKAGE",
  IMAGE = "IMAGE",
  HOME_ASSISTANT = "HOME_ASSISTANT",
  BINARY = "BINARY",
}

// ! The desktop updater installs every bundle the release publishes: the portable exe through the
// app's own signed swap, the deb and rpm packages through the system's administrator prompt. A
// server is updated by whoever runs it.
export const UPDATE_PATHS: Record<InstallKind, UpdatePath> = {
  [InstallKind.WINDOWS_INSTALLER]: UpdatePath.IN_APP,
  [InstallKind.WINDOWS_PORTABLE]: UpdatePath.IN_APP,
  [InstallKind.MACOS_APP]: UpdatePath.IN_APP,
  [InstallKind.LINUX_APPIMAGE]: UpdatePath.IN_APP,
  [InstallKind.LINUX_DEB]: UpdatePath.IN_APP_PACKAGE,
  [InstallKind.LINUX_RPM]: UpdatePath.IN_APP_PACKAGE,
  [InstallKind.DOCKER]: UpdatePath.IMAGE,
  [InstallKind.HOME_ASSISTANT]: UpdatePath.HOME_ASSISTANT,
  [InstallKind.SERVER]: UpdatePath.BINARY,
};

export const IN_APP_UPDATE_PATHS: ReadonlySet<UpdatePath> = new Set([
  UpdatePath.IN_APP,
  UpdatePath.IN_APP_PACKAGE,
]);

export const IMAGE_UPDATE_COMMANDS: readonly string[] = [
  "docker compose pull",
  "docker compose up -d",
];

// ! The path and service of the README's systemd section; the asset's own name comes
// from the server (`binary_asset` in the snapshot).
export const BINARY_PATH = `/usr/local/bin/${BINARY_NAME}`;
export const BINARY_SERVICE = BINARY_NAME;

// ! `relative`: the sparkles are placed on the button and spill out of it.
export const UPDATE_BADGE_CLASSES =
  "relative border-info-foreground/80 bg-info text-info-foreground hover:bg-info/80 hover:text-info-foreground";

export const MEGABYTE_UNIT = "megabyte";
export const BYTES_PER_MEGABYTE = 1_000_000;
