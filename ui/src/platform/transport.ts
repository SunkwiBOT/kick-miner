import {
  HttpMethod,
  type HttpRouteType,
  type PlatformServerMessageType,
  TauriCommand,
} from "../lib/api/api.constants";
import type { UnsubscribeType } from "../lib/api/tauri";
import { ProxyTestTarget } from "../lib/bindings/ProxyTestTarget";
import { RoutesApi } from "../lib/bindings/RoutesApi";

// ! This app's own commands' routes in a browser, beside the kit's (`lib/api/client.ts`).
export const PLATFORM_ROUTES = {
  [TauriCommand.ARM_KICK_LOGIN]: {
    route: RoutesApi.LOGIN_FLOW_KICK_LOGIN_ARM,
    method: HttpMethod.POST,
  },
} satisfies Partial<Record<TauriCommand, HttpRouteType>>;

export const PLATFORM_PROXY_TARGET = ProxyTestTarget.KICK;

// ! The push channel carries the shared messages only.
export type PlatformListenersType = Record<never, never>;

export const PLATFORM_SERVER_MESSAGES: readonly PlatformServerMessageType[] = [];

export const PLATFORM_DESKTOP_LISTENS: readonly ((
  listeners: PlatformListenersType,
) => Promise<UnsubscribeType>)[] = [];
