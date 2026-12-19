// ! Home Assistant's own routes: every app page under ingress is served below this prefix,
// on Home Assistant's origin, and an app's own pages live at `/config/app/<slug>/<page>`.
export const INGRESS_PATH_PREFIX = "/api/hassio_ingress/";

export const APP_PAGE_PATH = "/config/app";

export enum HomeAssistantAppPage {
  INFO = "info",
  CONFIG = "config",
}
