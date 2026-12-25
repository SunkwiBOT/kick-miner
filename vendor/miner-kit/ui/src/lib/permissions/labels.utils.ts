import { LocalApiPermission } from "../bindings/LocalApiPermission";
import { t } from "../i18n/i18n.svelte";
import { PermissionGroup } from "./permissions.constants";
import { siteHost } from "../site-account/site.utils";
import { strong } from "../text.utils";

export const PERMISSION_GROUP_LABELS: Record<PermissionGroup, () => string> = {
  [PermissionGroup.ACCOUNTS]: () => t.local_api_permission_group_accounts(),
  [PermissionGroup.DROPS]: () => t.local_api_permission_group_drops(),
  [PermissionGroup.POINTS]: () => t.local_api_permission_group_points(),
  [PermissionGroup.SETTINGS]: () => t.local_api_permission_group_settings(),
  [PermissionGroup.LOGS]: () => t.local_api_permission_group_logs(),
  [PermissionGroup.ADMIN]: () => t.local_api_permission_group_admin(),
};

export const PERMISSION_DESCRIPTIONS: Record<LocalApiPermission, () => string> = {
  [LocalApiPermission.ACCOUNTS_READ]: () => t.local_api_permission_accounts_read_description(),
  [LocalApiPermission.ACCOUNTS_WRITE]: () => t.local_api_permission_accounts_write_description(),
  [LocalApiPermission.ACCOUNTS_DELETE]: () => t.local_api_permission_accounts_delete_description(),
  [LocalApiPermission.DROPS_READ]: () => t.local_api_permission_drops_read_description(),
  [LocalApiPermission.DROPS_WRITE]: () => t.local_api_permission_drops_write_description(),
  [LocalApiPermission.POINTS_READ]: () => t.local_api_permission_points_read_description(),
  [LocalApiPermission.POINTS_WRITE]: () => t.local_api_permission_points_write_description(),
  [LocalApiPermission.POINTS_REDEEM]: () => t.local_api_permission_points_redeem_description(),
  [LocalApiPermission.POINTS_DELETE]: () => t.local_api_permission_points_delete_description(),
  [LocalApiPermission.SETTINGS_READ]: () =>
    t.local_api_permission_settings_read_description({ domain: strong(siteHost()) }),
  [LocalApiPermission.SETTINGS_WRITE]: () =>
    t.local_api_permission_settings_write_description({ domain: strong(siteHost()) }),
  [LocalApiPermission.LOGS_READ]: () => t.local_api_permission_logs_read_description(),
  [LocalApiPermission.ADMIN]: () => t.local_api_permission_admin_description(),
};
