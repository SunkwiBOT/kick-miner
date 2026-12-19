import { RequestKind } from "../lib/bindings/RequestKind";
import { t } from "../lib/i18n/i18n.svelte";

export const PLATFORM_REQUEST_KINDS: RequestKind[] = [
  RequestKind.AUTH,
  RequestKind.API,
  RequestKind.VIEWER_SOCKET,
  RequestKind.CATALOG,
];

export const PLATFORM_OTHER_REQUEST_KINDS: RequestKind[] = [];

export const PLATFORM_REQUESTS_LABEL = (): string => t.requests_types_kick();

export const PLATFORM_REQUEST_KIND_LABELS = {
  [RequestKind.API]: () => t.request_kind_api(),
  [RequestKind.VIEWER_SOCKET]: () => t.request_kind_viewer_socket(),
};

export const PLATFORM_REQUEST_KIND_HINTS = {
  [RequestKind.API]: () => t.request_kind_api_hint(),
  [RequestKind.VIEWER_SOCKET]: () => t.request_kind_viewer_socket_hint(),
};
