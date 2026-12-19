import { KICK_PROVIDER } from "./kick";
import { isProviderUrl, type ProviderType } from "./provider";

// ! Every platform the extension serves, in the order the popup lists them.
export const PROVIDERS: readonly ProviderType[] = [KICK_PROVIDER];

export const providerOfUrl = (url: string | undefined): ProviderType | undefined =>
  PROVIDERS.find((provider) => isProviderUrl(provider, url));
