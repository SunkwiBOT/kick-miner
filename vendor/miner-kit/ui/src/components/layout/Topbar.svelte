<script lang="ts">
  import { accountName } from "../../lib/accounts/account-name";
  import { CommandName } from "../../lib/bindings/CommandName";
  import { PauseScope } from "../../lib/accounts/account-state.constants";
  import { AccountState } from "../../lib/bindings/AccountState";
  import { accountState } from "../../lib/accounts/account-state.utils";
  import { ticker } from "../../lib/state/ticker.svelte";
  import { AccountStatus } from "../../lib/bindings/AccountStatus";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { BETA_PAGES, Page } from "../../lib/state/state.constants";
  import { account, app } from "../../lib/state/app.svelte";
  import { isAccountPage } from "../../lib/state/router";
  import { run } from "../../lib/state/session";
  import { wideLayout } from "../../lib/state/viewport.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import Avatar from "../ui/Avatar.svelte";
  import Part from "../ui/Part.svelte";
  import Parts from "../ui/Parts.svelte";
  import IconButton from "../ui/IconButton.svelte";
  import AccountStatusBadges from "../ui/AccountStatusBadges.svelte";
  import BetaBadge from "../ui/BetaBadge.svelte";
  import PauseControl from "../ui/PauseControl.svelte";
  import QuietWindowBadge from "../ui/QuietWindowBadge.svelte";
  import { AvatarSize } from "../ui/picture.constants";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { IconName } from "../../lib/icons.constants";
  import { MenuAlign } from "../ui/menu.constants";
  import UpdateBadge from "../updates/UpdateBadge.svelte";
  import UpdateConfirmDialog from "../updates/UpdateConfirmDialog.svelte";
  import ShellControls from "./ShellControls.svelte";

  type TopbarPropsType = { title: string; section: string | null };

  let { title, section }: TopbarPropsType = $props();

  const current = $derived(isAccountPage(app.page) ? account(app.selectedAccount) : null);

  const paused = $derived(
    current !== null && accountState(current, ticker.now) === AccountState.PAUSED,
  );

  let refreshing = $state(false);

  const refreshAccount = async (id: string): Promise<void> => {
    refreshing = true;
    await run({ command: CommandName.REFRESH_ACCOUNT, account_id: id });
    refreshing = false;
  };
</script>

<header
  class="@container flex min-h-14 flex-wrap items-center gap-2.5 border-b bg-card px-6 py-2.5 max-md:gap-2 max-md:px-3"
>
  {#if !wideLayout.current}
    <IconButton
      icon={IconName.MENU}
      label={t.nav_open_menu()}
      busy={false}
      disabled={false}
      variant={ButtonVariant.GHOST}
      size={ButtonSize.MD}
      onclick={() => (app.navDrawer = true)}
    />
  {/if}
  {#if current}
    <Avatar url={current.avatar_url} name={accountName(current)} size={AvatarSize.SM} />
  {/if}
  <h1 class="flex min-w-0 text-xl font-semibold max-md:text-lg">
    <Parts class="[&>.parts-row]:flex-nowrap">
      <Part><span class="truncate">{title}</span></Part>
      {#if section}<Part class="shrink-[100] @max-[45rem]:hidden">
          <span class="truncate">{section}</span>
        </Part>{/if}
    </Parts>
  </h1>
  {#if BETA_PAGES.has(app.page)}<BetaBadge />{/if}
  <span class="flex-1"></span>
  <UpdateBadge />
  {#if app.page !== Page.HOME}<QuietWindowBadge class="@max-[50rem]:hidden" />{/if}
  {#if current}
    {#if paused}<span
        class="contents @max-[40rem]:order-last @max-[40rem]:flex @max-[40rem]:basis-full"
      >
        <AccountStatusBadges account={current} />
      </span>
    {:else if wideLayout.current}<span class="contents @max-[65rem]:hidden">
        <AccountStatusBadges account={current} />
      </span>{/if}
    {#if current.status === AccountStatus.LOGIN_REQUIRED}
      <TextButton
        label={t.accounts_login_again()}
        icon={IconName.LOG_IN}
        variant={ButtonVariant.PRIMARY}
        size={ButtonSize.MD}
        type={ButtonType.BUTTON}
        disabled={false}
        onclick={() => (app.loginDialog = true)}
      />
    {:else}
      <PauseControl accounts={[current]} scope={PauseScope.ACCOUNT} align={MenuAlign.RIGHT} />
      <IconButton
        icon={IconName.REFRESH}
        label={t.account_refresh()}
        busy={refreshing}
        disabled={current.status === AccountStatus.PAUSED}
        variant={ButtonVariant.DEFAULT}
        size={ButtonSize.MD}
        onclick={() => refreshAccount(current.id)}
      />
    {/if}
  {/if}
  {#if app.snapshot && wideLayout.current}
    <ShellControls snapshot={app.snapshot} align={MenuAlign.RIGHT} />
  {/if}
</header>

<UpdateConfirmDialog />
