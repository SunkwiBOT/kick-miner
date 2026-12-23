<script lang="ts">
  import { isTauri } from "../../lib/api/tauri";
  import { testNotificationTarget } from "../../lib/api/client";
  import type { GlobalSettingsType } from "../../lib/bindings/GlobalSettingsType";
  import type { SnapshotType } from "../../lib/bindings/SnapshotType";
  import { DropReadyNotice } from "../../lib/bindings/DropReadyNotice";
  import type { NotificationTestRequestType } from "../../lib/bindings/NotificationTestRequestType";
  import { NotificationTarget } from "../../lib/bindings/NotificationTarget";
  import { describeCode, describeError } from "../../lib/errors/errors.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { accountOptions, visibleAccountIds } from "../../lib/accounts/account-filter.utils";
  import { siteHost } from "../../lib/site-account/site.utils";
  import { isSignedIn } from "../../lib/site-account/site-account.utils";
  import { app } from "../../lib/state/app.svelte";
  import { ToastKind } from "../../lib/state/state.constants";
  import { toast } from "../../lib/state/toasts";
  import { EXTENSION_MARK, strong } from "../../lib/text.utils";
  import { PLATFORM_SITE_EVENTS } from "../../platform/notifications";
  import { Input } from "$lib/components/ui/input";
  import BrowserNotificationsAccess from "./BrowserNotificationsAccess.svelte";
  import NotificationMessages from "../notifications/NotificationMessages.svelte";
  import ActionButton from "../ui/ActionButton.svelte";
  import FieldActions from "../ui/FieldActions.svelte";
  import FormField from "../ui/FormField.svelte";
  import Icon from "../ui/Icon.svelte";
  import Panel from "../ui/Panel.svelte";
  import SecretInput from "../ui/SecretInput.svelte";
  import MultiSelect from "../ui/MultiSelect.svelte";
  import RichText from "../ui/RichText.svelte";
  import Select from "../ui/Select.svelte";
  import Setting from "../ui/Setting.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { IconName } from "../../lib/icons.constants";
  import { MenuAlign } from "../ui/menu.constants";
  import { FIELD_GRID_CLASSES } from "./settings.constants";
  import { AppSettingRow } from "../../lib/state/routes.constants";
  import { coreLimits } from "../../lib/state/limits";
  import { shortDuration } from "../../lib/format.utils";
  import { HOUR_MS } from "../../lib/time/time.constants";
  import { NOTIFY_KEYS, NOTIFY_LABELS, SITE_NOTIFY_LABELS, TARGET_NAMES } from "./settings.utils";

  type SettingsNotificationsPropsType = {
    snapshot: SnapshotType;
    draft: GlobalSettingsType;
    invalid: boolean;
  };

  let {
    snapshot,
    draft = $bindable(),
    invalid = $bindable(),
  }: SettingsNotificationsPropsType = $props();

  const limits = $derived(coreLimits());
  const siteSignedIn = $derived(isSignedIn(snapshot.site_account.connection));

  let testing = $state<Record<NotificationTarget, boolean>>({
    [NotificationTarget.DISCORD]: false,
    [NotificationTarget.TELEGRAM]: false,
    [NotificationTarget.WEBHOOK]: false,
  });

  const testTarget = async (request: NotificationTestRequestType): Promise<void> => {
    testing[request.target] = true;

    try {
      const result = await testNotificationTarget(request);
      const target = TARGET_NAMES[result.target]();

      if (result.problem) {
        toast(ToastKind.ERROR, t.settings_test_failed_title(), {
          description: t.settings_test_failed({
            service: strong(target),
            error: describeCode(result.problem),
          }),
        });
      } else {
        toast(ToastKind.SUCCESS, t.settings_test_ok_title(), {
          description: t.settings_test_ok({ service: strong(target) }),
        });
      }
    } catch (e: unknown) {
      toast(ToastKind.ERROR, t.action_failed(), { description: describeError(e) });
    } finally {
      testing[request.target] = false;
    }
  };
</script>

{#snippet settings_discordMark()}<span class="text-brand-discord">
    <Icon name={IconName.DISCORD} size={16} />
  </span>{/snippet}

{#snippet settings_telegramMark()}<span class="text-brand-telegram">
    <Icon name={IconName.TELEGRAM} size={16} />
  </span>{/snippet}

{#snippet settings_webhookMark()}<span class="text-muted-foreground">
    <Icon name={IconName.WEBHOOK} size={16} />
  </span>{/snippet}

{#snippet settings_system_notificationsMark()}<span class="text-muted-foreground">
    <Icon name={IconName.BELL} size={16} />
  </span>{/snippet}

{#snippet settings_siteMark()}<span class="text-muted-foreground">
    <Icon name={IconName.GLOBE} size={16} />
  </span>{/snippet}

{#snippet discordField()}
  <SecretInput
    id="n-discord"
    class="font-mono"
    autocomplete="off"
    bind:value={draft.notifications.discord.webhook_url}
    placeholder="https://discord.com/api/webhooks/…"
  />
{/snippet}

{#snippet discordTest()}
  <ActionButton
    icon={IconName.DISCORD}
    label={t.settings_discord_test()}
    ariaLabel={`${t.settings_discord_test()} ${t.settings_discord()}`}
    busyLabel={t.common_testing()}
    busy={testing[NotificationTarget.DISCORD]}
    disabled={!draft.notifications.discord.webhook_url.trim()}
    variant={ButtonVariant.DEFAULT}
    size={ButtonSize.MD}
    type={ButtonType.BUTTON}
    onclick={() =>
      void testTarget({
        target: NotificationTarget.DISCORD,
        webhook_url: draft.notifications.discord.webhook_url,
        identity: draft.notifications.discord.identity,
      })}
  />
{/snippet}

<Panel title={t.settings_notifications()}>
  <div class="flex flex-col gap-5">
    <section class="flex min-w-0 flex-col">
      <h3 class="pb-2 text-sm font-semibold">{t.settings_notifications_targets()}</h3>
      <!-- ! Discord and Telegram share one section and one message format under both: a single
      editor for the two, neither inside the other. -->
      <div class="flex flex-col gap-3 rounded-lg border p-3" data-chat-targets>
        <h4 class="text-sm font-semibold">{t.notify_chat_targets()}</h4>
        <div class="grid items-start gap-x-6 gap-y-2 @3xl:grid-cols-2">
          <div class="flex min-w-0 flex-col">
            <Setting
              title={t.settings_discord()}
              lead={settings_discordMark}
              checked={draft.notifications.discord.enabled}
              disabled={false}
              onchange={(enabled) => (draft.notifications.discord.enabled = enabled)}
            />
            {#if draft.notifications.discord.enabled}
              <div class="pb-3">
                <FormField id="n-discord" label={t.settings_discord_url()}>
                  <FieldActions field={discordField} actions={discordTest} />
                </FormField>
                <Setting
                  title={t.notify_identity()}
                  description={t.notify_identity_hint()}
                  checked={draft.notifications.discord.identity}
                  disabled={false}
                  onchange={(identity) => (draft.notifications.discord.identity = identity)}
                />
              </div>
            {/if}
          </div>
          <div class="flex min-w-0 flex-col @3xl:-ml-3 @3xl:border-l @3xl:pl-3" data-column-rule>
            <Setting
              title={t.settings_telegram()}
              lead={settings_telegramMark}
              checked={draft.notifications.telegram.enabled}
              disabled={false}
              onchange={(enabled) => (draft.notifications.telegram.enabled = enabled)}
            />
            {#if draft.notifications.telegram.enabled}
              <div class="pb-3">
                <div class={FIELD_GRID_CLASSES}>
                  <FormField id="n-tg-token" label={t.settings_telegram_token()}>
                    <SecretInput
                      id="n-tg-token"
                      class="font-mono"
                      autocomplete="off"
                      bind:value={draft.notifications.telegram.bot_token}
                    />
                  </FormField>
                  <FormField id="n-tg-chat" label={t.settings_telegram_chat()}>
                    <Input
                      id="n-tg-chat"
                      class="font-mono"
                      bind:value={draft.notifications.telegram.chat_id}
                    />
                  </FormField>
                </div>
                <div class="flex flex-wrap justify-end gap-2 pt-2">
                  <ActionButton
                    icon={IconName.TELEGRAM}
                    label={t.settings_telegram_test()}
                    ariaLabel={`${t.settings_telegram_test()} ${t.settings_telegram()}`}
                    busyLabel={t.common_testing()}
                    busy={testing[NotificationTarget.TELEGRAM]}
                    disabled={!draft.notifications.telegram.bot_token.trim() ||
                      !draft.notifications.telegram.chat_id.trim()}
                    variant={ButtonVariant.DEFAULT}
                    size={ButtonSize.MD}
                    type={ButtonType.BUTTON}
                    onclick={() =>
                      void testTarget({
                        target: NotificationTarget.TELEGRAM,
                        bot_token: draft.notifications.telegram.bot_token,
                        chat_id: draft.notifications.telegram.chat_id,
                      })}
                  />
                </div>
              </div>
            {/if}
          </div>
        </div>
        {#if draft.notifications.discord.enabled || draft.notifications.telegram.enabled}
          <NotificationMessages
            {snapshot}
            bind:draft
            bind:invalid
            shown={draft.notifications.discord.enabled
              ? NotificationTarget.DISCORD
              : NotificationTarget.TELEGRAM}
          />
        {/if}
      </div>
      <div class="grid items-start gap-x-8 *:border-t @3xl:grid-cols-2" data-notify-targets>
        <div class="flex flex-col">
          <Setting
            title={t.settings_webhook()}
            lead={settings_webhookMark}
            checked={draft.notifications.webhook.enabled}
            disabled={false}
            onchange={(enabled) => (draft.notifications.webhook.enabled = enabled)}
          />
          {#if draft.notifications.webhook.enabled}
            <div class="pb-3">
              <div class={FIELD_GRID_CLASSES}>
                <FormField id="n-wh" label={t.settings_webhook_url()}>
                  <SecretInput
                    id="n-wh"
                    class="font-mono"
                    autocomplete="off"
                    bind:value={draft.notifications.webhook.url}
                  />
                </FormField>
                <FormField id="n-wh-auth" label={t.settings_webhook_auth()}>
                  <SecretInput
                    id="n-wh-auth"
                    class="font-mono"
                    autocomplete="off"
                    bind:value={draft.notifications.webhook.authorization}
                  />
                </FormField>
              </div>
              {#if snapshot.public_dashboard}
                <Setting
                  title={t.settings_webhook_allow_local()}
                  description={t.settings_webhook_allow_local_hint()}
                  checked={draft.notifications.webhook.allow_local}
                  disabled={false}
                  onchange={(allowed) => (draft.notifications.webhook.allow_local = allowed)}
                />
              {/if}
              <div class="flex flex-wrap justify-end gap-2 pt-2">
                <ActionButton
                  icon={IconName.WEBHOOK}
                  label={t.settings_webhook_test()}
                  ariaLabel={`${t.settings_webhook_test()} ${t.settings_webhook()}`}
                  busyLabel={t.common_testing()}
                  busy={testing[NotificationTarget.WEBHOOK]}
                  disabled={!draft.notifications.webhook.url.trim()}
                  variant={ButtonVariant.DEFAULT}
                  size={ButtonSize.MD}
                  type={ButtonType.BUTTON}
                  onclick={() =>
                    void testTarget({
                      target: NotificationTarget.WEBHOOK,
                      url: draft.notifications.webhook.url,
                      authorization: draft.notifications.webhook.authorization,
                      allow_local: draft.notifications.webhook.allow_local,
                    })}
                />
              </div>
            </div>
          {/if}
        </div>
        {#if isTauri()}
          <Setting
            title={t.settings_system_notifications()}
            lead={settings_system_notificationsMark}
            checked={draft.notifications.system}
            disabled={false}
            onchange={(enabled) => (draft.notifications.system = enabled)}
          />
        {/if}
        {#if !isTauri()}
          <div class="flex flex-col" data-browser-notifications-setting>
            <Setting
              title={t.settings_browser_notifications()}
              description={t.settings_browser_notifications_hint()}
              lead={settings_system_notificationsMark}
              checked={draft.notifications.browser}
              disabled={false}
              onchange={(enabled) => (draft.notifications.browser = enabled)}
            />
            {#if draft.notifications.browser}
              <BrowserNotificationsAccess />
            {/if}
          </div>
        {/if}
        <div class="flex flex-col">
          <Setting
            title={t.settings_update_notifications()}
            lead={settings_system_notificationsMark}
            checked={draft.notifications.system_update}
            disabled={false}
            onchange={(enabled) => (draft.notifications.system_update = enabled)}
          />
          {#if !isTauri() && draft.notifications.system_update}
            <BrowserNotificationsAccess />
          {/if}
        </div>
        <!-- ! Closed until opened: its events show under its title, the room under them only
        while they show. -->
        <details class="group/site col-span-full flex flex-col open:pb-3" data-site-notifications>
          <summary
            class="flex cursor-pointer list-none items-center gap-2 py-3 text-sm font-medium text-foreground [&::-webkit-details-marker]:hidden"
          >
            {@render settings_siteMark()}<span class="flex-1">
              {t.settings_site_notifications()}
            </span>
            <Icon
              name={IconName.DOWN}
              size={16}
              class="text-muted-foreground transition-transform group-open/site:rotate-180"
            />
          </summary>
          <p class="pb-1 text-hint text-muted-foreground">
            <RichText
              text={siteSignedIn
                ? t.settings_site_notifications_hint({
                    domain: strong(siteHost()),
                    extension: EXTENSION_MARK,
                  })
                : t.settings_site_notifications_signed_out({
                    domain: strong(siteHost()),
                    extension: EXTENSION_MARK,
                  })}
            />
          </p>
          {#each PLATFORM_SITE_EVENTS as key (key)}
            <Setting
              title={SITE_NOTIFY_LABELS[key]()}
              checked={draft.notifications.site[key]}
              disabled={false}
              onchange={(enabled) => (draft.notifications.site[key] = enabled)}
            />
          {/each}
          {#if !siteSignedIn}
            <div class="pt-2">
              <TextButton
                label={t.account_sign_in()}
                icon={IconName.LOG_IN}
                variant={ButtonVariant.OUTLINE}
                size={ButtonSize.SM}
                type={ButtonType.BUTTON}
                disabled={false}
                onclick={() => (app.accountDialog = true)}
              />
            </div>
          {/if}
        </details>
      </div>
    </section>
    <section class="flex min-w-0 flex-col">
      <h3 class="pb-2 text-sm font-semibold">{t.settings_notifications_events()}</h3>
      {#if snapshot.accounts.length > 0}
        <div class="flex flex-col gap-1.5 pb-3" role="group" aria-labelledby="n-accounts">
          <span id="n-accounts" class="text-sm font-medium">{t.notify_accounts()}</span>
          <div class="w-full max-w-72">
            <MultiSelect
              values={visibleAccountIds(snapshot.accounts, draft.notifications.muted_accounts)}
              options={accountOptions(snapshot.accounts)}
              label={t.notify_accounts()}
              allLabel={t.common_accounts_all()}
              noneLabel={t.common_accounts_none()}
              countLabel={(count) => t.common_accounts_count({ accountCount: strong(count) })}
              align={MenuAlign.LEFT}
              searchable={true}
              onchange={(notified) =>
                (draft.notifications.muted_accounts = snapshot.accounts
                  .map((account) => account.id)
                  .filter((id) => !notified.includes(id)))}
            />
          </div>
          <p class="text-hint text-muted-foreground">{t.notify_accounts_hint()}</p>
        </div>
      {/if}
      <div class="grid items-start gap-x-8 *:border-t @3xl:grid-cols-2" data-notify-events>
        {#each NOTIFY_KEYS as key (key)}
          {#if key === "drop_ready"}
            <div data-setting-row={AppSettingRow.DROP_READY}>
              <Setting
                title={NOTIFY_LABELS[key]()}
                info={t.notify_drop_ready_info({ setting: strong(t.account_drops_auto_claim()) })}
                checked={draft.notifications.events[key]}
                disabled={false}
                onchange={(enabled) => (draft.notifications.events[key] = enabled)}
              />
              {#if draft.notifications.events[key]}
                <div class="flex flex-col gap-1.5 pb-3">
                  <div class="w-full max-w-72">
                    <Select
                      value={draft.notifications.drop_ready}
                      options={[
                        { value: DropReadyNotice.EACH, label: t.notify_drop_ready_each() },
                        { value: DropReadyNotice.CAMPAIGN, label: t.notify_drop_ready_campaign() },
                      ]}
                      label={NOTIFY_LABELS[key]()}
                      align={MenuAlign.LEFT}
                      onchange={(notice) => (draft.notifications.drop_ready = notice)}
                    />
                  </div>
                  <p class="text-hint text-muted-foreground">
                    <RichText
                      text={t.notify_drop_ready_reminder({
                        hours: strong(shortDuration(limits.drop_ready_reminder_hours * HOUR_MS)),
                      })}
                    />
                  </p>
                </div>
              {/if}
            </div>
          {:else}
            <Setting
              title={NOTIFY_LABELS[key]()}
              checked={draft.notifications.events[key]}
              disabled={false}
              onchange={(enabled) => (draft.notifications.events[key] = enabled)}
            />
          {/if}
        {/each}
      </div>
    </section>
  </div>
</Panel>
