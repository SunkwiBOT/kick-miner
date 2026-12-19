import axios from "axios";

import { toApiError } from "../errors/errors.utils";
import { BASE_PATH } from "../state/routes.utils";
import { REQUEST_TIMEOUT_MS } from "./api.constants";

type QueryValueType = string | number | boolean | readonly (string | number)[] | null | undefined;

const queryString = (params: Record<string, QueryValueType>): string => {
  const query = new URLSearchParams();

  for (const [key, value] of Object.entries(params)) {
    if (value === undefined || value === null) {
      continue;
    }

    query.append(key, Array.isArray(value) ? value.join(",") : String(value));
  }

  return query.toString();
};

// ! The app's own root, never the current route's directory (`basePathOf`, `http.utils.ts`).
export const basePath = `${BASE_PATH}/`;

export const http = axios.create({
  baseURL: basePath,
  timeout: REQUEST_TIMEOUT_MS,
  headers: { Accept: "application/json" },
  paramsSerializer: { serialize: queryString },
  // ! No XSRF cookie on the server: skipping axios's read of it saves a cookieStore round trip per request.
  withXSRFToken: false,
});

// ! RoutesApi (generated from the server's own axum routes) is always
// root-absolute ("/api/…"): axum needs that, but an absolute path ignores
// `baseURL` and always resolves against the origin, dropping any path
// prefix. Stripping the leading slash here, in one place, keeps RoutesApi
// itself a single source of truth for every caller (the server's own axum
// router, the desktop app's Tauri commands table, and the dashboard here).
http.interceptors.request.use((config) => {
  if (config.url?.startsWith("/")) {
    config.url = config.url.slice(1);
  }

  return config;
});

http.interceptors.response.use(undefined, (e: unknown) => Promise.reject(toApiError(e)));
