import { LocalApiPermission } from "../bindings/LocalApiPermission";

export enum PermissionGroup {
  ACCOUNTS = "ACCOUNTS",
  DROPS = "DROPS",
  POINTS = "POINTS",
  SETTINGS = "SETTINGS",
  LOGS = "LOGS",
  ADMIN = "ADMIN",
}

export const PERMISSION_GROUPS: { group: PermissionGroup; permissions: LocalApiPermission[] }[] = [
  {
    group: PermissionGroup.ACCOUNTS,
    permissions: [
      LocalApiPermission.ACCOUNTS_READ,
      LocalApiPermission.ACCOUNTS_WRITE,
      LocalApiPermission.ACCOUNTS_DELETE,
    ],
  },
  {
    group: PermissionGroup.DROPS,
    permissions: [LocalApiPermission.DROPS_READ, LocalApiPermission.DROPS_WRITE],
  },
  {
    group: PermissionGroup.POINTS,
    permissions: [
      LocalApiPermission.POINTS_READ,
      LocalApiPermission.POINTS_WRITE,
      LocalApiPermission.POINTS_REDEEM,
      LocalApiPermission.POINTS_DELETE,
    ],
  },
  {
    group: PermissionGroup.SETTINGS,
    permissions: [LocalApiPermission.SETTINGS_READ, LocalApiPermission.SETTINGS_WRITE],
  },
  { group: PermissionGroup.LOGS, permissions: [LocalApiPermission.LOGS_READ] },
  { group: PermissionGroup.ADMIN, permissions: [LocalApiPermission.ADMIN] },
];

// ! The name `docs/LOCAL-API.md` uses (`accounts:read`), not the wire one.
export const permissionId = (permission: LocalApiPermission): string =>
  permission.toLowerCase().replace(/_(?=[a-z]+$)/, ":");
