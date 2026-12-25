<script lang="ts">
  import { PauseScope } from "../../lib/accounts/account-state.constants";
  import { userPaused } from "../../lib/accounts/account-state.utils";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { AccountStatus } from "../../lib/bindings/AccountStatus";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { app } from "../../lib/state/app.svelte";
  import { AppSettingRow, AppSettingsSection } from "../../lib/state/routes.constants";
  import { openSetting } from "../../lib/state/section-spy.svelte";
  import { Page } from "../../lib/state/state.constants";
  import { ticker } from "../../lib/state/ticker.svelte";
  import ResumeButton from "../ui/ResumeButton.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";

  // ! Beside the text that says the account on this page is stopped: what starts it again, or the
  // way to the daily pause that stops them all.
  type AccountStoppedActionPropsType = { account: AccountSnapshotType };

  let { account }: AccountStoppedActionPropsType = $props();
</script>

{#if account.status === AccountStatus.LOGIN_REQUIRED}
  <TextButton
    label={t.accounts_login_again()}
    icon={IconName.LOG_IN}
    variant={ButtonVariant.OUTLINE}
    size={ButtonSize.SM}
    type={ButtonType.BUTTON}
    disabled={false}
    onclick={() => (app.loginDialog = true)}
  />
{:else if userPaused(account.settings, ticker.now)}
  <ResumeButton
    accounts={[account]}
    scope={PauseScope.ACCOUNT}
    variant={ButtonVariant.OUTLINE}
    size={ButtonSize.SM}
  />
{:else if app.snapshot?.quiet_window_active}
  <TextButton
    label={t.overview_open_setting()}
    icon={IconName.SETTINGS}
    variant={ButtonVariant.OUTLINE}
    size={ButtonSize.SM}
    type={ButtonType.BUTTON}
    disabled={false}
    onclick={() =>
      openSetting(Page.SETTINGS, AppSettingsSection.GENERAL, AppSettingRow.QUIET_WINDOW)}
  />
{/if}
