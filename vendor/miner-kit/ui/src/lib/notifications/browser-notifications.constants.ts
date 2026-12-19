export enum BrowserPermission {
  DEFAULT = "default",
  GRANTED = "granted",
  DENIED = "denied",
}

export const BROWSER_PERMISSIONS: Record<NotificationPermission, BrowserPermission> = {
  default: BrowserPermission.DEFAULT,
  granted: BrowserPermission.GRANTED,
  denied: BrowserPermission.DENIED,
};

// ! Why this browser cannot show the dashboard's notifications at all, whatever it would answer:
// no Notification API, or a page opened over plain HTTP on another machine of the network (the
// API only exists in a secure context: HTTPS, or localhost).
export enum BrowserNotificationBlock {
  UNSUPPORTED = "UNSUPPORTED",
  INSECURE = "INSECURE",
}
