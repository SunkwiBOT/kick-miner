import type { BrowserNoticeType } from "../bindings/BrowserNoticeType";
import { logError } from "../errors/log.utils";
import { APP_ICON_URL } from "../partners.constants";
import { KEY_STORAGE_UPDATE_BANNER } from "../state/storage.constants";
import { recall, remember } from "../state/storage.utils";
import {
  askBrowserNotifications,
  browserNotificationBlock,
  browserNotificationPermission,
  followForcedAccess,
  showBrowserNotification,
} from "./browser-notification.utils";
import {
  BrowserPermission,
  type BrowserNotificationBlock,
} from "./browser-notifications.constants";

type BrowserNotificationsStateType = {
  block: BrowserNotificationBlock | null;
  permission: BrowserPermission | null;
  bannerDismissed: boolean;
};

// ! Shared by the Settings button and the Home banner: an answer given in one hides the other.
export const browserNotifications = $state<BrowserNotificationsStateType>({
  block: browserNotificationBlock(),
  permission: browserNotificationPermission(),
  bannerDismissed: recall(KEY_STORAGE_UPDATE_BANNER) !== null,
});

const readBrowserNotificationAccess = (): void => {
  browserNotifications.block = browserNotificationBlock();
  browserNotifications.permission = browserNotificationPermission();
};

followForcedAccess(readBrowserNotificationAccess);

// ! The answer can also change in the browser's own site settings, or in another tab. A browser
// that cannot report it keeps the answer read at load and after each ask.
if (browserNotifications.permission !== null && "permissions" in navigator) {
  navigator.permissions.query({ name: "notifications" }).then(
    (status) => {
      status.onchange = readBrowserNotificationAccess;
    },
    (e: unknown) => logError("notification permission not watched", e),
  );
}

export const allowBrowserNotifications = async (): Promise<void> => {
  browserNotifications.permission = await askBrowserNotifications();
};

export const dismissUpdateBanner = (): void => {
  browserNotifications.bannerDismissed = true;
  remember(KEY_STORAGE_UPDATE_BANNER, String(true));
};

// ! A notice the server pushed because « Browser notifications » is on: shown only where this
// browser allows it, every open dashboard under the event's tag, so the browser keeps one.
export const showNotice = (notice: BrowserNoticeType): void => {
  if (browserNotifications.permission !== BrowserPermission.GRANTED) {
    return;
  }

  showBrowserNotification({
    title: notice.title,
    body: notice.body,
    icon: APP_ICON_URL,
    image: notice.image,
    tag: notice.tag,
  }).catch((e: unknown) => logError("browser notification not shown", e));
};
