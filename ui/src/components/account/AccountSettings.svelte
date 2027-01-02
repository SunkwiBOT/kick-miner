<script lang="ts">
  import { untrack } from "svelte";

  import { siteHost } from "../../lib/site-account/site.utils";
  import { AccountStatus } from "../../lib/bindings/AccountStatus";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { PLATFORM_FARM_SWITCHES } from "../../platform/account-switches";
  import { accountRemoval } from "../../platform/accounts";
  import type { SnapshotType } from "../../lib/bindings/SnapshotType";
  import { type AccountSwitchType, dropsSwitches } from "../../lib/accounts/account-switches";
  import { PauseScope } from "../../lib/accounts/account-state.constants";
  import { maskProxyCredentials } from "../../lib/accounts/accounts.utils";
  import { maskId } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { app } from "../../lib/state/app.svelte";
  import { editsOf } from "../../lib/state/edits.svelte";
  import { navigate } from "../../lib/state/router";
  import { AccountSettingRow, AccountSettingsSection } from "../../lib/state/routes.constants";
  import { run } from "../../lib/state/session";
  import { AccountField, Page } from "../../lib/state/state.constants";
  import { accountPerson, EXTENSION_MARK, linkMarker, strong } from "../../lib/text.utils";
  import AccountHeading from "../ui/AccountHeading.svelte";
  import AvatarButton from "../ui/AvatarButton.svelte";
  import ConfirmDialog from "../ui/ConfirmDialog.svelte";
  import CopyButton from "../ui/CopyButton.svelte";
  import Meta from "../ui/Meta.svelte";
  import SiteConnectionNotice from "../site-account/SiteConnectionNotice.svelte";
  import Panel from "../ui/Panel.svelte";
  import PauseControl from "../ui/PauseControl.svelte";
  import Setting from "../ui/Setting.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { MenuAlign } from "../ui/menu.constants";
  import { CopyLayout, MetaLayout } from "../ui/ui.constants";
  import { PROXY_EXAMPLE } from "./account.constants";
  import PredictionExceptions from "./PredictionExceptions.svelte";
  import PredictionRetention from "./PredictionRetention.svelte";
  import NicknameButton from "../ui/NicknameButton.svelte";
  import ExclusionModules from "./exclusions/ExclusionModules.svelte";
  import AccountCopySection from "./settings/AccountCopySection.svelte";
  import SwitchedPart from "../ui/SwitchedPart.svelte";
  import AccountSwitches from "./settings/AccountSwitches.svelte";
  import AccountSlotsSection from "./settings/AccountSlotsSection.svelte";
  import AccountProxySection from "./settings/AccountProxySection.svelte";
  import AccountSettingsSections from "./settings/AccountSettingsSections.svelte";

  type AccountSettingsPropsType = { account: AccountSnapshotType; snapshot: SnapshotType };

  let { account, snapshot }: AccountSettingsPropsType = $props();

  const edits = editsOf(
    untrack(() => account.id),
    Page.ACCOUNT_SETTINGS,
  );
  const shown = $derived(edits.applied(account.settings));

  let confirming = $state(false);
  let removing = $state(false);

  const pointsSwitches: AccountSwitchType[] = [
    {
      key: AccountSettingRow.PREDICTION_HISTORY,
      field: AccountField.PREDICTION_HISTORY,
      title: () => t.account_points_prediction_history(),
      hint: () => t.account_points_prediction_history_hint({ page: linkMarker(0) }),
      links: () => [{ label: t.nav_stats(), open: () => navigate(Page.STATS) }],
      on: (settings) => settings.channel_points.prediction_history,
      set: (settings, on) => {
        settings.channel_points.prediction_history = on;
      },
    },
    {
      key: AccountSettingRow.PREDICTION_DETAILS,
      field: AccountField.PREDICTION_DETAILS,
      title: () => t.account_points_prediction_details(),
      hint: () => t.account_points_prediction_details_hint(),
      on: (settings) => settings.channel_points.prediction_details,
      set: (settings, on) => {
        settings.channel_points.prediction_details = on;
      },
      under: (settings) => settings.channel_points.prediction_history,
    },
  ];

  const remove = async (): Promise<void> => {
    removing = true;

    const removed = await run(accountRemoval.command(account, false));

    removing = false;

    if (removed) {
      confirming = false;
      navigate(Page.HOME);
    }
  };
</script>

{#snippet copy(field: string, value: string)}
  <CopyButton
    text={() => value}
    label={t.common_copy()}
    copiedLabel={t.common_copied()}
    name={t.common_copy_named({ copiedItem: field })}
    layout={CopyLayout.ICON}
    size={ButtonSize.SM}
  />
{/snippet}

{#snippet accountSection()}
  <Panel title={t.settings_section_account_account()}>
    <AccountHeading
      {account}
      subtitle={account.status === AccountStatus.PAUSED
        ? t.account_state_paused_hint()
        : t.account_state_running_hint()}
    >
      {#snippet actions()}
        <PauseControl accounts={[account]} scope={PauseScope.ACCOUNT} align={MenuAlign.LEFT} />
        <TextButton
          label={t.accounts_login_again()}
          icon={IconName.LOG_IN}
          variant={ButtonVariant.OUTLINE}
          size={ButtonSize.MD}
          type={ButtonType.BUTTON}
          disabled={false}
          onclick={() => (app.loginDialog = true)}
        />
      {/snippet}
    </AccountHeading>
    <dl
      class="m-0 grid grid-cols-[repeat(auto-fit,minmax(min(200px,100%),1fr))] gap-x-6 gap-y-3 border-t pt-4"
    >
      <Meta
        label={t.nickname()}
        value={account.nickname ?? ""}
        layout={MetaLayout.STACKED}
        mono={false}
      >
        {#snippet after()}<NicknameButton {account} />{/snippet}
      </Meta>
      <Meta
        label={t.avatar()}
        value={account.chosen_avatar ? t.avatar_chosen() : t.avatar_platform()}
        layout={MetaLayout.STACKED}
        mono={false}
      >
        {#snippet after()}<AvatarButton {account} />{/snippet}
      </Meta>
      <Meta
        label={t.account_kick_name()}
        value={account.display_name}
        layout={MetaLayout.STACKED}
        mono={false}
      >
        {#snippet after()}{@render copy(t.account_kick_name(), account.display_name)}{/snippet}
      </Meta>
      <Meta
        label={t.account_kick_login()}
        value={account.login}
        layout={MetaLayout.STACKED}
        mono={true}
      >
        {#snippet after()}{@render copy(t.account_kick_login(), account.login)}{/snippet}
      </Meta>
      <Meta
        label={t.account_kick_id()}
        value={maskId(account.id)}
        layout={MetaLayout.STACKED}
        mono={true}
      >
        {#snippet after()}{@render copy(t.account_kick_id(), account.id)}{/snippet}
      </Meta>
    </dl>
    <p class="text-hint text-muted-foreground">{t.account_kick_hint()}</p>
    <div class="border-t pt-1" data-setting-row="sync_account" data-spotlight-item>
      <Setting
        title={t.account_sync_account()}
        description={t.account_sync_account_hint({
          domain: strong(siteHost()),
          minutes: strong(snapshot.site_account.sync_minutes),
          extension: EXTENSION_MARK,
        })}
        checked={shown.sync_account}
        disabled={false}
        onchange={(value) =>
          edits.set(AccountField.SYNC_ACCOUNT, (settings) => (settings.sync_account = value))}
      />
    </div>
    <AccountSwitches {account} switches={PLATFORM_FARM_SWITCHES} rowClass="border-t pt-1" />
    <SiteConnectionNotice />
  </Panel>
{/snippet}

{#snippet proxySection()}
  <AccountProxySection
    {account}
    placeholder={maskProxyCredentials(snapshot.settings.default_proxy) || PROXY_EXAMPLE}
  />
{/snippet}

{#snippet slotsSection()}
  <AccountSlotsSection {account} />
{/snippet}

{#snippet dropsSection()}
  <Panel
    title={t.settings_section_account_drops()}
    description={t.settings_section_account_drops_hint()}
  >
    <div><AccountSwitches {account} switches={dropsSwitches()} /></div>
  </Panel>
{/snippet}

{#snippet pointsSection()}
  <Panel title={t.settings_section_account_points()}>
    <div><AccountSwitches {account} switches={pointsSwitches} /></div>
    <SwitchedPart on={shown.channel_points.prediction_history} class="flex flex-col gap-4">
      <PredictionExceptions
        {account}
        settings={shown}
        onchange={(apply) => edits.set(AccountField.PREDICTION_EXCEPT, apply)}
      />
      <PredictionRetention
        value={shown.channel_points.prediction_retention}
        saved={account.settings.channel_points.prediction_retention}
        onchange={(value) =>
          edits.set(
            AccountField.PREDICTION_RETENTION,
            (settings) => (settings.channel_points.prediction_retention = value),
          )}
      />
    </SwitchedPart>
  </Panel>
{/snippet}

{#snippet copySection()}
  <AccountCopySection {account} />
{/snippet}

{#snippet exclusionsSection()}
  <ExclusionModules {account} focus={[]} />
{/snippet}

{#snippet removeSection()}
  <Panel title={t.account_remove()} description={t.settings_section_account_remove_hint()}>
    <div>
      <TextButton
        label={t.account_remove()}
        icon={IconName.TRASH}
        variant={ButtonVariant.DANGER}
        size={ButtonSize.MD}
        type={ButtonType.BUTTON}
        disabled={false}
        onclick={() => (confirming = true)}
      />
    </div>
  </Panel>
{/snippet}

<AccountSettingsSections
  {account}
  sections={[
    {
      key: AccountSettingsSection.ACCOUNT,
      label: () => t.settings_section_account_account(),
      icon: IconName.USERS,
      body: accountSection,
    },
    {
      key: AccountSettingsSection.PROXY,
      label: () => t.settings_section_account_proxy(),
      icon: IconName.GLOBE,
      body: proxySection,
    },
    {
      key: AccountSettingsSection.SLOTS,
      label: () => t.account_slots_title(),
      icon: IconName.TV,
      body: slotsSection,
    },
    {
      key: AccountSettingsSection.DROPS,
      label: () => t.settings_section_account_drops(),
      icon: IconName.GIFT,
      body: dropsSection,
    },
    {
      key: AccountSettingsSection.POINTS,
      label: () => t.settings_section_account_points(),
      icon: IconName.CHANNEL_POINTS,
      body: pointsSection,
    },
    {
      key: AccountSettingsSection.EXCLUSIONS,
      label: () => t.settings_section_account_exclusions(),
      icon: IconName.EYE_OFF,
      body: exclusionsSection,
    },
    {
      key: AccountSettingsSection.COPY,
      label: () => t.settings_copy_title(),
      icon: IconName.COPY,
      body: copySection,
    },
    {
      key: AccountSettingsSection.REMOVE,
      label: () => t.account_remove(),
      icon: IconName.TRASH,
      body: removeSection,
      danger: true,
    },
  ]}
/>

<ConfirmDialog
  open={confirming}
  title={t.accounts_remove_title()}
  text={accountRemoval.text([account])}
  people={[accountPerson(account)]}
  confirmLabel={t.common_remove()}
  busyLabel={t.common_removing()}
  confirmIcon={IconName.TRASH}
  confirmVariant={ButtonVariant.DANGER}
  busy={removing}
  onconfirm={remove}
  oncancel={() => (confirming = false)}
/>
