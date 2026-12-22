import { KickPage } from "../lib/bindings/KickPage";

// ! A channel's address on Kick, and the login it names.
export const PLATFORM_CHANNEL_HOST = "kick.com/";

// ! Same rules as `util::normalize_login` in the core.
export const PLATFORM_LOGIN_PATTERN = /^[a-z0-9_-]{1,25}$/;

// ! `popout/<login>/chat` is a channel's own pop-out chat.
const POPOUT = "popout";
const KICK_PAGES: ReadonlySet<string> = new Set(Object.values(KickPage));

// ! The login an address's path names: none for one of Kick's own pages.
export const loginInPath = (parts: string[]): string => {
  const first = parts.at(0);

  if (first === POPOUT) return parts.at(1) ?? "";

  return (first !== undefined && KICK_PAGES.has(first) ? "" : first) ?? "";
};
