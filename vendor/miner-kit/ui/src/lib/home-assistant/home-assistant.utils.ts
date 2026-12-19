import {
  APP_PAGE_PATH,
  type HomeAssistantAppPage,
  INGRESS_PATH_PREFIX,
} from "./home-assistant.constants";

// ! Only a page served through ingress shares Home Assistant's origin: opened on the app's
// own port, a root-relative link would point at the dashboard itself.
export const servedByIngress = (): boolean =>
  window.location.pathname.startsWith(INGRESS_PATH_PREFIX);

export const appPageUrl = (slug: string, page: HomeAssistantAppPage): string =>
  `${APP_PAGE_PATH}/${encodeURIComponent(slug)}/${page}`;
