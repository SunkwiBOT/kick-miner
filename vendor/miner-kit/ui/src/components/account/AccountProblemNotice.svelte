<script lang="ts">
  import { accountProblemView } from "../../lib/accounts/account-problem.utils";
  import { accountState } from "../../lib/accounts/account-state.utils";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { AccountState } from "../../lib/bindings/AccountState";
  import type { ErrorApiMessage } from "../../lib/bindings/ErrorApiMessage";
  import type { GlobalSettingsType } from "../../lib/bindings/GlobalSettingsType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { app } from "../../lib/state/app.svelte";
  import { ticker } from "../../lib/state/ticker.svelte";
  import { PLATFORM_SIGN_IN_ERRORS } from "../../platform/errors";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import ErrorLogsLink from "../ui/ErrorLogsLink.svelte";
  import Notice from "../ui/Notice.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { NoticeTone } from "../ui/ui.constants";

  type AccountProblemNoticePropsType = {
    account: AccountSnapshotType;
    problem: ErrorApiMessage;
    settings: GlobalSettingsType;
  };

  let { account, problem, settings }: AccountProblemNoticePropsType = $props();

  const view = $derived(accountProblemView(problem, account, settings.default_proxy, ticker.now));
  const signIn = $derived(PLATFORM_SIGN_IN_ERRORS.includes(problem));
  const tone = $derived(
    accountState(account, ticker.now) === AccountState.ERROR
      ? NoticeTone.DANGER
      : NoticeTone.WARNING,
  );
</script>

{#snippet fix()}
  {#if signIn}<TextButton
      label={t.accounts_login_again()}
      icon={IconName.LOG_IN}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.SM}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={() => (app.loginDialog = true)}
    />{/if}
  {#if view.openProxy}<TextButton
      label={t.account_open_proxy()}
      icon={IconName.GLOBE}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.SM}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={view.openProxy}
    />{/if}
{/snippet}

<div data-account-problem={problem}>
  <Notice
    {tone}
    title={view.title ?? undefined}
    text={view.text}
    actions={signIn || view.openProxy ? fix : undefined}
  >
    {#snippet after()}<ErrorLogsLink accountId={account.id} />{/snippet}
  </Notice>
</div>
