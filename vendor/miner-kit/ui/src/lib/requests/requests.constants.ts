import { PLATFORM_OTHER_REQUEST_KINDS, PLATFORM_REQUEST_KINDS } from "../../platform/requests";
import { RequestKind } from "../bindings/RequestKind";

export enum RequestKindGroup {
  PLATFORM = "PLATFORM",
  OTHER = "OTHER",
}

export const REQUEST_KIND_GROUPS: readonly { group: RequestKindGroup; kinds: RequestKind[] }[] = [
  { group: RequestKindGroup.PLATFORM, kinds: PLATFORM_REQUEST_KINDS },
  {
    group: RequestKindGroup.OTHER,
    kinds: [
      ...PLATFORM_OTHER_REQUEST_KINDS,
      RequestKind.DISCORD,
      RequestKind.TELEGRAM,
      RequestKind.WEBHOOK,
      RequestKind.PICTURE,
      RequestKind.UPDATE_CHECK,
      RequestKind.UPDATE_DOWNLOAD,
      RequestKind.PROXY_TEST,
    ],
  },
];

export const DESKTOP_ONLY_KINDS: ReadonlySet<RequestKind> = new Set([
  RequestKind.PICTURE,
  RequestKind.UPDATE_DOWNLOAD,
]);

export const REQUESTS_PAGE_SIZE = 100;

export const GROUP_COUNT_PREFIX = "×";
export const TIME_RANGE_SEPARATOR = "–";
export const PART_SEPARATOR = " · ";

// ! The only 2xx-adjacent status the feed client expects: an ETag revalidation hit.
export const HTTP_STATUS_NOT_MODIFIED = 304;

export const TARGET_BREAK_AFTER = "/";
