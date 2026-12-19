import {
  BROWSER_PERMISSIONS,
  BrowserNotificationBlock,
  BrowserPermission,
} from "./browser-notifications.constants";

type BrowserAccessType = { block: BrowserNotificationBlock | null; permission: BrowserPermission };

// ! The demo's scenarios show each state on any machine: a browser that blocks notifications, or a
// dashboard opened over plain HTTP. Nothing else sets it.
let forced: BrowserAccessType | null = null;
// ! The dashboard's state of the answer, read again when a scenario forces it after the load.
let reread: (() => void) | null = null;

export const followForcedAccess = (read: () => void): void => {
  reread = read;
};

export const forceBrowserNotificationAccess = (access: BrowserAccessType): void => {
  forced = access;
  reread?.();
};

export const browserNotificationBlock = (): BrowserNotificationBlock | null => {
  if (forced) {
    return forced.block;
  }

  if (!("Notification" in window)) {
    return BrowserNotificationBlock.UNSUPPORTED;
  }

  return window.isSecureContext ? null : BrowserNotificationBlock.INSECURE;
};

export const browserNotificationPermission = (): BrowserPermission | null => {
  if (browserNotificationBlock() !== null) {
    return null;
  }

  return forced ? forced.permission : BROWSER_PERMISSIONS[Notification.permission];
};

export const askBrowserNotifications = async (): Promise<BrowserPermission | null> => {
  if (!forced && browserNotificationPermission() === BrowserPermission.DEFAULT) {
    await Notification.requestPermission();
  }

  return browserNotificationPermission();
};

export type BrowserNotificationType = {
  title: string;
  body: string;
  icon: string;
  image?: string;
  tag: string;
};

// ! Through the dashboard's service worker when it has one: Chrome for Android grants the
// permission yet refuses the `Notification` constructor. A click brings the dashboard back.
export const showBrowserNotification = async ({
  title,
  ...options
}: BrowserNotificationType): Promise<void> => {
  const registration =
    "serviceWorker" in navigator ? await navigator.serviceWorker.getRegistration() : undefined;

  if (registration) {
    await registration.showNotification(title, options);

    return;
  }

  const notification = new Notification(title, options);

  notification.onclick = () => window.focus();
};
