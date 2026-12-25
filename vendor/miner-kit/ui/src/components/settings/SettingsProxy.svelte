<script lang="ts">
  import { siteHost } from "../../lib/site-account/site.utils";
  import { PROXY_TARGET } from "../../platform/platform.constants";
  import { testProxy } from "../../lib/api/client";
  import type { GlobalSettingsType } from "../../lib/bindings/GlobalSettingsType";
  import { ProxyTestTarget } from "../../lib/bindings/ProxyTestTarget";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { AppSettingRow } from "../../lib/state/routes.constants";
  import { ToastKind } from "../../lib/state/state.constants";
  import { failureToast, toast } from "../../lib/state/toasts";
  import { strong } from "../../lib/text.utils";
  import ActionButton from "../ui/ActionButton.svelte";
  import FieldActions from "../ui/FieldActions.svelte";
  import FormField from "../ui/FormField.svelte";
  import Panel from "../ui/Panel.svelte";
  import SecretInput from "../ui/SecretInput.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { IconName } from "../../lib/icons.constants";
  import { PROXY_EXAMPLE } from "../account/account.constants";
  import { proxyHint } from "./settings.utils";

  type SettingsProxyPropsType = {
    draft: GlobalSettingsType;
  };

  let { draft = $bindable() }: SettingsProxyPropsType = $props();

  let testing = $state<ProxyTestTarget | undefined>();

  const REACHED: Record<ProxyTestTarget, (latency: number) => string> = {
    [PROXY_TARGET]: (latency) => t.settings_proxy_ok({ ms: strong(latency) }),
    [ProxyTestTarget.ACCOUNT]: (latency) =>
      t.settings_account_proxy_ok({ domain: strong(siteHost()), ms: strong(latency) }),
  };

  const checkProxy = async (target: ProxyTestTarget, proxy: string): Promise<void> => {
    testing = target;

    try {
      toast(ToastKind.SUCCESS, t.settings_proxy_ok_title(), {
        description: REACHED[target](await testProxy(proxy.trim(), target)),
      });
    } catch (e: unknown) {
      failureToast(e);
    } finally {
      testing = undefined;
    }
  };
</script>

{#snippet defaultInput()}
  <SecretInput
    id="default-proxy"
    class="font-mono"
    autocomplete="off"
    bind:value={draft.default_proxy}
    placeholder={PROXY_EXAMPLE}
  />
{/snippet}

{#snippet defaultTest()}
  <ActionButton
    icon={IconName.GLOBE}
    label={t.settings_proxy_test()}
    ariaLabel={`${t.settings_proxy_test()} ${t.settings_default_proxy()}`}
    busyLabel={t.common_testing()}
    busy={testing === PROXY_TARGET}
    disabled={!draft.default_proxy.trim() || testing !== undefined}
    variant={ButtonVariant.DEFAULT}
    size={ButtonSize.MD}
    type={ButtonType.BUTTON}
    onclick={() => checkProxy(PROXY_TARGET, draft.default_proxy)}
  />
{/snippet}

{#snippet accountProxyInput()}
  <SecretInput
    id="account-proxy"
    class="font-mono"
    autocomplete="off"
    bind:value={draft.account_proxy}
    placeholder={PROXY_EXAMPLE}
  />
{/snippet}

{#snippet accountProxyTest()}
  <ActionButton
    icon={IconName.GLOBE}
    label={t.settings_proxy_test()}
    ariaLabel={`${t.settings_proxy_test()} ${t.settings_account_proxy()}`}
    busyLabel={t.common_testing()}
    busy={testing === ProxyTestTarget.ACCOUNT}
    disabled={!draft.account_proxy.trim() || testing !== undefined}
    variant={ButtonVariant.DEFAULT}
    size={ButtonSize.MD}
    type={ButtonType.BUTTON}
    onclick={() => checkProxy(ProxyTestTarget.ACCOUNT, draft.account_proxy)}
  />
{/snippet}

<Panel title={t.settings_proxy()}>
  <div data-setting-row={AppSettingRow.DEFAULT_PROXY} data-spotlight-item>
    <FormField id="default-proxy" label={t.settings_default_proxy()} hint={proxyHint()}>
      <FieldActions field={defaultInput} actions={defaultTest} />
    </FormField>
  </div>
  <FormField
    id="account-proxy"
    label={t.settings_account_proxy()}
    hint={`${t.settings_account_proxy_hint({ domain: strong(siteHost()) })} ${proxyHint()}`}
  >
    <FieldActions field={accountProxyInput} actions={accountProxyTest} />
  </FormField>
</Panel>
