<script lang="ts">
  import { untrack } from "svelte";

  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { editsOf } from "../../../lib/state/edits.svelte";
  import { AccountField, Page } from "../../../lib/state/state.constants";
  import { proxyHint } from "../../settings/settings.utils";
  import Panel from "../../ui/Panel.svelte";
  import ProxyField from "../../ui/ProxyField.svelte";

  type AccountProxySectionPropsType = { account: AccountSnapshotType; placeholder: string };

  let { account, placeholder }: AccountProxySectionPropsType = $props();

  const edits = editsOf(
    untrack(() => account.id),
    Page.ACCOUNT_SETTINGS,
  );
  const shown = $derived(edits.applied(account.settings));
</script>

<Panel title={t.settings_section_account_proxy()} description={t.account_proxy_hint({ count: 1 })}>
  <ProxyField
    id="account-proxy"
    label={t.account_proxy({ count: 1 })}
    hint={proxyHint()}
    proxy={shown.proxy}
    onProxyChange={(value) => edits.set(AccountField.PROXY, (settings) => (settings.proxy = value))}
    proxyPlaceholder={placeholder}
  />
</Panel>
