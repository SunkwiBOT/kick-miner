import type { SendResult } from "../miner-client";

// ! One platform the extension serves: where its sign-in lives in the browser, and how to reach
// the user's own miner for it. Adding a platform is one more provider, nothing else.
export type ProviderType = {
  id: string;
  // ! Shown in texts: the platform, its site, and the miner that farms it.
  platform: string;
  site: string;
  siteUrl: string;
  // ! The host permissions reading the sign-in needs, asked for at install.
  siteOrigins: string[];
  sessionCookie: string;
  minerName: string;
  // ! The desktop app's temporary local server, listening while « Add an account » is open.
  desktopMinerUrl: string;
  routes: { submit: string };
  // ! The miner's refusal codes of a sent session, as the popup words them.
  refusals: Partial<Record<string, SendResult>>;
  // ! The miner's own answer to a session it added, told from a page answering in its place.
  accepted: (body: unknown) => boolean;
};

export const isProviderUrl = (provider: ProviderType, url: string | undefined): boolean => {
  if (!url || !URL.canParse(url)) {
    return false;
  }

  const { protocol, hostname } = new URL(url);
  const host = new URL(provider.siteUrl).hostname;

  return protocol === "https:" && (hostname === host || hostname.endsWith(`.${host}`));
};
