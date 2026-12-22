<script lang="ts">
  import type { Snippet } from "svelte";

  import { maskProxyCredentials } from "../../lib/accounts/accounts.utils";
  import { maskToken, type TokenLineType } from "../../lib/accounts/token-import.utils";
  import type { AccountSettingsPatchType } from "../../lib/bindings/AccountSettingsPatchType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { app } from "../../lib/state/app.svelte";
  import ActionButton from "../ui/ActionButton.svelte";
  import AvatarImage from "../ui/AvatarImage.svelte";
  import NameList from "../ui/NameList.svelte";
  import { NameListKind } from "../ui/link.constants";
  import { PictureKind } from "../ui/picture.constants";
  import ProxyField from "../ui/ProxyField.svelte";
  import RichText from "../ui/RichText.svelte";
  import Setting from "../ui/Setting.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { PROXY_EXAMPLE } from "../account/account.constants";

  type ImportTokensSettingsStepPropsType = {
    importable: TokenLineType[];
    alreadyAddedCount: number;
    patch: AccountSettingsPatchType;
    overwriteExisting: boolean;
    committing: boolean;
    commitError: string | null;
    actions: Snippet | undefined;
    onback: () => void;
    oncommit: () => void;
  };

  let {
    importable,
    alreadyAddedCount,
    patch = $bindable(),
    overwriteExisting = $bindable(),
    committing,
    commitError,
    actions = $bindable(),
    onback,
    oncommit,
  }: ImportTokensSettingsStepPropsType = $props();

  // ! The step's buttons go up to the dialog's footer. The next step mounts
  // before this one is torn down, so the dialog clears the footer, not the step.
  $effect.pre(() => {
    actions = footer;
  });
</script>

<div class="flex flex-col gap-1">
  <h3 class="text-base font-semibold">
    {t.import_tokens_settings_step_title({ count: importable.length })}
  </h3>
  <p class="text-hint text-muted-foreground">
    {t.import_tokens_settings_step_hint({ count: importable.length })}
  </p>
</div>
<NameList kind={NameListKind.WRAP} class="gap-x-4 gap-y-2 text-hint">
  {#each importable as line, index (index)}
    <li class="inline-flex min-w-0 items-center gap-1.5 font-semibold">
      <AvatarImage
        url={line.check?.avatar_url}
        name={line.check?.display_name ?? maskToken(line.token)}
        kind={PictureKind.PERSON}
        class="size-5 text-initial-xs"
      />
      {line.check?.display_name ?? maskToken(line.token)}
    </li>
  {/each}
</NameList>
<ProxyField
  id="import-tokens-proxy"
  label={t.account_proxy({ count: importable.length })}
  hint={t.account_proxy_hint({ count: importable.length })}
  proxy={patch.proxy}
  onProxyChange={(proxy) => (patch = { ...patch, proxy })}
  proxyPlaceholder={maskProxyCredentials(app.snapshot?.settings.default_proxy ?? "") ||
    PROXY_EXAMPLE}
/>
{#if alreadyAddedCount > 0}
  <Setting
    title={t.import_tokens_overwrite_existing_label({ count: alreadyAddedCount })}
    checked={overwriteExisting}
    disabled={false}
    onchange={(value) => (overwriteExisting = value)}
  />
{/if}
{#if commitError}
  <p class="text-destructive" role="alert"><RichText text={commitError} /></p>
{/if}

{#snippet footer()}
  <TextButton
    label={t.common_back()}
    icon={IconName.ARROW_LEFT}
    variant={ButtonVariant.OUTLINE}
    size={ButtonSize.MD}
    type={ButtonType.BUTTON}
    disabled={committing}
    onclick={onback}
  />
  <ActionButton
    icon={IconName.CHECK}
    label={t.login_tokens_submit({ count: importable.length })}
    busyLabel={t.common_saving()}
    busy={committing}
    disabled={committing || importable.length === 0}
    variant={ButtonVariant.PRIMARY}
    size={ButtonSize.MD}
    type={ButtonType.BUTTON}
    onclick={oncommit}
  />
{/snippet}
