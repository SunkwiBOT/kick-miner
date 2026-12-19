import { isTauri } from "../api/tauri";
import { EventKind } from "../bindings/EventKind";
import { EVENT_KIND_LABELS } from "../events/labels.utils";
import { t } from "../i18n/i18n.svelte";
import {
  browserNotificationPermission,
  showBrowserNotification,
} from "../notifications/browser-notification.utils";
import { BrowserPermission } from "../notifications/browser-notifications.constants";
import { app } from "../state/app.svelte";
import { recall, remember } from "../state/storage.utils";
import { KEY_STORAGE_UPDATE_NOTIFIED } from "../state/storage.constants";
import { APP_ICON_URL } from "../partners.constants";
import { UPDATE_NOTIFICATION_TAG } from "./updates.constants";
import { logError } from "../errors/log.utils";

// ! The desktop app shows it from the backend; in a browser, every open tab
// receives the event or a snapshot naming the version, and the stored version keeps it to one notification.
export const notifyUpdate = (version: string | undefined): void => {
  if (
    isTauri() ||
    version === undefined ||
    !app.snapshot?.settings.notifications.system_update ||
    browserNotificationPermission() !== BrowserPermission.GRANTED ||
    recall(KEY_STORAGE_UPDATE_NOTIFIED) === version
  ) {
    return;
  }

  remember(KEY_STORAGE_UPDATE_NOTIFIED, version);

  showBrowserNotification({
    title: EVENT_KIND_LABELS[EventKind.UPDATE_AVAILABLE](),
    body: t.ev_update_available({ version }),
    icon: APP_ICON_URL,
    tag: UPDATE_NOTIFICATION_TAG,
  }).catch((e: unknown) => logError("update notification not shown", e));
};
