import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { ErrorApiMessage } from "../bindings/ErrorApiMessage";
import type { GlobalSettingsType } from "../bindings/GlobalSettingsType";
import { describeCode } from "../errors/errors.utils";
import { t } from "../i18n/i18n.svelte";

// ! A platform out of reach points where to look: the account's own proxy, else the default one
// it falls back on, else the connection itself.
export const accountProblemText = (
  problem: ErrorApiMessage,
  account: Pick<AccountSnapshotType, "settings">,
  settings: Pick<GlobalSettingsType, "default_proxy">,
): string => {
  if (problem !== ErrorApiMessage.NETWORK_ERROR) {
    return describeCode(problem);
  }

  if (account.settings.proxy.trim()) {
    return t.account_network_own_proxy();
  }

  return settings.default_proxy.trim()
    ? t.account_network_default_proxy()
    : t.account_network_direct();
};
