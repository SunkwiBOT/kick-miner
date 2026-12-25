<script lang="ts">
  import {
    createLocalApiToken,
    createWebhook,
    deleteWebhook,
    fetchLocalApiTokens,
    fetchWebhookDeliveries,
    fetchWebhooks,
    regenerateWebhookSecret,
    revokeLocalApiToken,
    testWebhook,
    updateWebhook,
    fetchLocalApiServerStatus,
    startLocalApiServer,
    stopLocalApiServer,
    switchLocalApi,
  } from "../../lib/api/client";
  import { isTauri } from "../../lib/api/tauri";
  import { sameValue } from "../../lib/compare.utils";
  import { EventKind } from "../../lib/bindings/EventKind";
  import { LocalApiReach } from "../../lib/bindings/LocalApiReach";
  import { LocalApiServerProblem } from "../../lib/bindings/LocalApiServerProblem";
  import type { LocalApiServerStatusType } from "../../lib/bindings/LocalApiServerStatusType";
  import { LocalApiPermission } from "../../lib/bindings/LocalApiPermission";
  import { LocalApiPreset } from "../../lib/bindings/LocalApiPreset";
  import { LocalApiTokenExpiry } from "../../lib/bindings/LocalApiTokenExpiry";
  import type { LocalApiTokenViewType } from "../../lib/bindings/LocalApiTokenViewType";
  import { WebhookDeliveryOutcome } from "../../lib/bindings/WebhookDeliveryOutcome";
  import type { WebhookDeliveryType } from "../../lib/bindings/WebhookDeliveryType";
  import type { WebhookViewType } from "../../lib/bindings/WebhookViewType";
  import { EVENT_ICONS, MINING_TYPE_ALL } from "../../lib/events/events.constants";
  import { kindGroupsOf } from "../../lib/events/events.utils";
  import { EVENT_KIND_LABELS, KIND_GROUP_LABELS } from "../../lib/events/labels.utils";
  import { permissionId } from "../../lib/permissions/permissions.constants";
  import type { ErrorApiMessage } from "../../lib/bindings/ErrorApiMessage";
  import { toApiError } from "../../lib/errors/errors.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { ToastKind } from "../../lib/state/state.constants";
  import { failureToast, toast } from "../../lib/state/toasts";
  import { strong } from "../../lib/text.utils";
  import { relativeTime } from "../../lib/time/time.utils";
  import ActionButton from "../ui/ActionButton.svelte";
  import Badge from "../ui/Badge.svelte";
  import ChoiceCards from "../ui/ChoiceCards.svelte";
  import Notice from "../ui/Notice.svelte";
  import ConfirmDialog from "../ui/ConfirmDialog.svelte";
  import CopyButton from "../ui/CopyButton.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import ExternalButton from "../ui/ExternalButton.svelte";
  import FormField from "../ui/FormField.svelte";
  import IconButton from "../ui/IconButton.svelte";
  import List from "../ui/List.svelte";
  import ListRow from "../ui/ListRow.svelte";
  import LoadingSkeleton from "../ui/LoadingSkeleton.svelte";
  import ErrorLogsLink from "../ui/ErrorLogsLink.svelte";
  import FailedState from "../ui/FailedState.svelte";
  import MultiSelect from "../ui/MultiSelect.svelte";
  import Panel from "../ui/Panel.svelte";
  import PermissionPicker from "./PermissionPicker.svelte";
  import SecretDialog from "../ui/SecretDialog.svelte";
  import Select from "../ui/Select.svelte";
  import Setting from "../ui/Setting.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import Toggle from "../ui/Toggle.svelte";
  import Value from "../ui/Value.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { Input } from "$lib/components/ui/input";
  import { IconName } from "../../lib/icons.constants";
  import { MenuAlign } from "../ui/menu.constants";
  import { CopyLayout, NoticeTone } from "../ui/ui.constants";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import { app } from "../../lib/state/app.svelte";
  import { ticker } from "../../lib/state/ticker.svelte";
  import { REPO_URL } from "../../platform/platform.constants";

  // ! The reference of the version running, as its own routes and events.
  const docsUrl = $derived(`${REPO_URL}/blob/v${app.snapshot?.version}/docs/LOCAL-API.md`);

  // ! Not a preset of the core: picking it shows the permissions one by one.
  const CUSTOM = "CUSTOM";

  type PermissionChoiceType = LocalApiPreset | typeof CUSTOM;

  const PRESET_LABELS: Record<LocalApiPreset, () => string> = {
    [LocalApiPreset.READ_ONLY]: () => t.local_api_preset_read_only(),
    [LocalApiPreset.CONTROL]: () => t.local_api_preset_control(),
    [LocalApiPreset.ADMIN]: () => t.local_api_preset_admin(),
  };

  const EXPIRY_LABELS: Record<LocalApiTokenExpiry, () => string> = {
    [LocalApiTokenExpiry.NEVER]: () => t.local_api_expiry_never(),
    [LocalApiTokenExpiry.THIRTY_DAYS]: () => t.local_api_expiry_thirty_days(),
    [LocalApiTokenExpiry.NINETY_DAYS]: () => t.local_api_expiry_ninety_days(),
    [LocalApiTokenExpiry.ONE_YEAR]: () => t.local_api_expiry_one_year(),
  };

  const DELIVERY_MEANINGS: Record<WebhookDeliveryOutcome, BadgeMeaning> = {
    [WebhookDeliveryOutcome.DELIVERED]: BadgeMeaning.DONE,
    [WebhookDeliveryOutcome.FAILED]: BadgeMeaning.ERROR,
    [WebhookDeliveryOutcome.CANCELLED]: BadgeMeaning.OFF,
  };

  const DELIVERY_LABELS: Record<WebhookDeliveryOutcome, () => string> = {
    [WebhookDeliveryOutcome.DELIVERED]: () => t.local_api_delivery_outcome_delivered(),
    [WebhookDeliveryOutcome.FAILED]: () => t.local_api_delivery_outcome_failed(),
    [WebhookDeliveryOutcome.CANCELLED]: () => t.local_api_delivery_outcome_cancelled(),
  };
  const choiceOptions: { value: PermissionChoiceType; label: string }[] = $derived([
    ...Object.values(LocalApiPreset).map((value) => ({ value, label: PRESET_LABELS[value]() })),
    { value: CUSTOM, label: t.local_api_preset_custom() },
  ]);
  const expiryOptions = $derived(
    Object.values(LocalApiTokenExpiry).map((value) => ({ value, label: EXPIRY_LABELS[value]() })),
  );

  const eventGroups = kindGroupsOf(MINING_TYPE_ALL);
  const eventKinds = [...new Set(eventGroups.flatMap((entry) => entry.kinds))];
  const eventOptions = $derived(
    eventGroups.flatMap((entry) =>
      entry.kinds.map((kind) => ({
        value: kind,
        label: EVENT_KIND_LABELS[kind](),
        icon: EVENT_ICONS[kind],
        group: KIND_GROUP_LABELS[entry.group](),
      })),
    ),
  );

  const parseList = (value: string): string[] =>
    value
      .split(",")
      .map((entry) => entry.trim())
      .filter(Boolean);

  // ! `null` while read; a failed read is told with its retry, never shown as an empty list.
  let tokens = $state<LocalApiTokenViewType[] | null>(null);
  let webhooks = $state<WebhookViewType[] | null>(null);
  let tokensProblem = $state<ErrorApiMessage | null>(null);
  let webhooksProblem = $state<ErrorApiMessage | null>(null);

  // ! The desktop app opens a port of its own (`local_api_server_*`); a server answers the local
  // API at the dashboard's own address.
  const desktop = isTauri();
  const DASHBOARD_ADDRESS = new URL(document.baseURI).href.replace(/\/$/, "");
  const LOOPBACK = "127.0.0.1";

  let server = $state<LocalApiServerStatusType | null>(null);
  let portDialogOpen = $state(false);
  let portValue = $state<number | null>(null);
  let portReach = $state<LocalApiReach>(LocalApiReach.THIS_COMPUTER);
  let portProblem = $state<LocalApiServerProblem | null>(null);
  let opening = $state(false);
  let closing = $state(false);

  const localApi = $derived(app.snapshot?.settings.local_api);

  $effect(() => {
    if (desktop) {
      fetchLocalApiServerStatus()
        .then((status) => (server = status))
        .catch(failureToast);
    }
  });

  const problemText = (problem: LocalApiServerProblem, port: number): string => {
    switch (problem) {
      case LocalApiServerProblem.PORT_IN_USE:
        return t.local_api_problem_port_in_use({ port: strong(port) });
      case LocalApiServerProblem.PORT_REFUSED:
        return t.local_api_problem_port_refused({ port: strong(port) });
      case LocalApiServerProblem.PORT_OUT_OF_RANGE:
        return t.local_api_port_hint({
          min: strong(server?.port_min ?? port),
          max: strong(server?.port_max ?? port),
        });
      case LocalApiServerProblem.SERVER_FAILED:
        return t.local_api_problem_server_failed();
    }
  };

  const reachChoices = $derived([
    {
      value: LocalApiReach.THIS_COMPUTER,
      title: t.local_api_reach_this_computer(),
      description: t.local_api_reach_this_computer_hint({ address: strong(LOOPBACK) }),
    },
    {
      value: LocalApiReach.LOCAL_NETWORK,
      title: t.local_api_reach_local_network(),
      description: t.local_api_reach_local_network_hint(),
    },
  ]);

  const portValid = $derived(
    server !== null &&
      portValue !== null &&
      Number.isInteger(portValue) &&
      portValue >= server.port_min &&
      portValue <= server.port_max,
  );

  const portForm = $derived({ port: portValue, reach: portReach });
  let portOpened = $state<typeof portForm | null>(null);
  const portDirty = $derived(!sameValue(portForm, portOpened));

  const openPortDialog = (): void => {
    portValue = localApi?.port ?? null;
    portReach = localApi?.reach ?? LocalApiReach.THIS_COMPUTER;
    portProblem = null;
    portOpened = $state.snapshot(portForm);
    portDialogOpen = true;
  };

  const openPort = async (): Promise<void> => {
    if (!portValid || portValue === null) {
      return;
    }

    opening = true;

    try {
      const status = await startLocalApiServer(portValue, portReach);

      server = status;
      portProblem = status.problem ?? null;

      if (status.problem === undefined) {
        portDialogOpen = false;
      }
    } catch (e: unknown) {
      failureToast(e);
    } finally {
      opening = false;
    }
  };

  let switching = $state(false);

  const switchServerApi = async (enabled: boolean): Promise<void> => {
    switching = true;

    try {
      await switchLocalApi(enabled);
    } catch (e: unknown) {
      failureToast(e);
    } finally {
      switching = false;
    }
  };

  const closePort = async (): Promise<void> => {
    closing = true;

    try {
      server = await stopLocalApiServer();
    } catch (e: unknown) {
      failureToast(e);
    } finally {
      closing = false;
    }
  };

  const loadTokens = async (): Promise<void> => {
    tokens = null;
    tokensProblem = null;

    try {
      tokens = await fetchLocalApiTokens();
    } catch (e: unknown) {
      tokensProblem = toApiError(e).code;
    }
  };

  const loadWebhooks = async (): Promise<void> => {
    webhooks = null;
    webhooksProblem = null;

    try {
      webhooks = await fetchWebhooks();
    } catch (e: unknown) {
      webhooksProblem = toApiError(e).code;
    }
  };

  $effect(() => {
    void loadTokens();
    void loadWebhooks();
  });

  let newTokenOpen = $state(false);
  let tokenName = $state("");
  let tokenChoice = $state<PermissionChoiceType>(LocalApiPreset.READ_ONLY);
  let tokenPermissions = $state<LocalApiPermission[]>([]);
  let tokenExpiry = $state<LocalApiTokenExpiry>(LocalApiTokenExpiry.NEVER);
  let tokenAllowlist = $state("");
  let creatingToken = $state(false);
  let createdTokenSecret = $state<string | null>(null);
  let revokingToken = $state<LocalApiTokenViewType | null>(null);
  let revokingBusy = $state(false);

  const expired = (token: LocalApiTokenViewType): boolean =>
    token.expires_at !== undefined && new Date(token.expires_at).getTime() <= ticker.now;

  const tokenDetails = (token: LocalApiTokenViewType): string[] => [
    ...(token.expires_at && !expired(token)
      ? [
          t.local_api_token_expires({
            expiryTime: strong(relativeTime(token.expires_at, ticker.now)),
          }),
        ]
      : []),
    ...(token.allowlist.length > 0
      ? [t.local_api_token_allowed({ addresses: strong(token.allowlist.join(", ")) })]
      : []),
    token.last_used_at
      ? t.local_api_token_last_used({
          lastUsedTime: strong(relativeTime(token.last_used_at, ticker.now)),
        })
      : t.local_api_token_never_used(),
  ];

  const tokenReady = $derived(
    tokenName.trim() !== "" && (tokenChoice !== CUSTOM || tokenPermissions.length > 0),
  );

  const tokenForm = $derived({
    name: tokenName.trim(),
    choice: tokenChoice,
    permissions: tokenPermissions,
    expiry: tokenExpiry,
    allowlist: tokenAllowlist.trim(),
  });
  let tokenOpened = $state<typeof tokenForm | null>(null);
  const tokenDirty = $derived(!sameValue(tokenForm, tokenOpened));

  const openNewToken = (): void => {
    tokenName = "";
    tokenChoice = LocalApiPreset.READ_ONLY;
    tokenPermissions = [];
    tokenExpiry = LocalApiTokenExpiry.NEVER;
    tokenAllowlist = "";
    tokenOpened = $state.snapshot(tokenForm);
    newTokenOpen = true;
  };

  const submitNewToken = async (): Promise<void> => {
    creatingToken = true;

    try {
      const response = await createLocalApiToken({
        name: tokenName.trim(),
        preset: tokenChoice === CUSTOM ? undefined : tokenChoice,
        permissions: tokenChoice === CUSTOM ? tokenPermissions : [],
        allowlist: parseList(tokenAllowlist),
        expiry: tokenExpiry,
      });

      tokens = [...(tokens ?? []), response.token];
      newTokenOpen = false;
      createdTokenSecret = response.secret;
    } catch (e: unknown) {
      failureToast(e);
    } finally {
      creatingToken = false;
    }
  };

  const confirmRevoke = async (): Promise<void> => {
    const revoked = revokingToken;

    if (!revoked) {
      return;
    }

    revokingBusy = true;

    try {
      await revokeLocalApiToken(revoked.id);
      tokens = (tokens ?? []).filter((token) => token.id !== revoked.id);
      revokingToken = null;
    } catch (e: unknown) {
      failureToast(e);
    } finally {
      revokingBusy = false;
    }
  };

  let newWebhookOpen = $state(false);
  let webhookUrl = $state("");
  let webhookEvents = $state<EventKind[]>([]);
  let webhookAllowPrivate = $state(false);
  let creatingWebhook = $state(false);
  let createdWebhookSecret = $state<string | null>(null);
  let regeneratedSecret = $state<string | null>(null);
  let deletingWebhook = $state<WebhookViewType | null>(null);
  let deletingBusy = $state(false);
  let regeneratingWebhook = $state<WebhookViewType | null>(null);
  let regeneratingBusy = $state(false);
  let busyWebhookId = $state<string | null>(null);
  let testingWebhookId = $state<string | null>(null);
  let deliveriesFor = $state<WebhookViewType | null>(null);
  let deliveries = $state<WebhookDeliveryType[] | null>(null);
  let deliveriesProblem = $state<ErrorApiMessage | null>(null);

  const isEventKind = (name: string): name is EventKind =>
    (Object.values(EventKind) as string[]).includes(name);

  // ! The core keeps an event it no longer knows by name: shown as is.
  const eventLabel = (name: string): string =>
    isEventKind(name) ? EVENT_KIND_LABELS[name]() : name;

  // ! No event listed subscribes to every event, future ones included.
  const eventsSummary = (events: string[]): string =>
    events.length === 0 ? t.local_api_webhook_all_events() : events.map(eventLabel).join(", ");

  // ! The address is sealed at rest and may carry a key: the list shows its host, the
  // deliveries window the whole address.
  const hostOf = (url: string): string => {
    try {
      return new URL(url).host;
    } catch (e: unknown) {
      return url;
    }
  };

  const webhookReady = $derived(
    webhookUrl.trim() !== "" && webhookEvents.length > 0 && !creatingWebhook,
  );

  const webhookForm = $derived({
    url: webhookUrl.trim(),
    events: webhookEvents,
    allowPrivate: webhookAllowPrivate,
  });
  let webhookOpened = $state<typeof webhookForm | null>(null);
  const webhookDirty = $derived(!sameValue(webhookForm, webhookOpened));

  const openNewWebhook = (): void => {
    webhookUrl = "";
    webhookEvents = [...eventKinds];
    webhookAllowPrivate = false;
    webhookOpened = $state.snapshot(webhookForm);
    newWebhookOpen = true;
  };

  const submitNewWebhook = async (): Promise<void> => {
    creatingWebhook = true;

    try {
      const response = await createWebhook({
        url: webhookUrl.trim(),
        // ! Every event ticked subscribes to every event, future ones included.
        events: webhookEvents.length === eventKinds.length ? [] : webhookEvents,
        allow_private: webhookAllowPrivate,
      });

      webhooks = [...(webhooks ?? []), response.webhook];
      newWebhookOpen = false;
      createdWebhookSecret = response.secret;
    } catch (e: unknown) {
      failureToast(e);
    } finally {
      creatingWebhook = false;
    }
  };

  const toggleWebhook = async (webhook: WebhookViewType): Promise<void> => {
    busyWebhookId = webhook.id;

    try {
      await updateWebhook({ id: webhook.id, enabled: !webhook.enabled });
      webhooks = (webhooks ?? []).map((entry) =>
        entry.id === webhook.id ? { ...entry, enabled: !entry.enabled } : entry,
      );
    } catch (e: unknown) {
      failureToast(e);
    } finally {
      busyWebhookId = null;
    }
  };

  const runTest = async (webhook: WebhookViewType): Promise<void> => {
    testingWebhookId = webhook.id;

    try {
      const delivery = await testWebhook(webhook.id);

      if (delivery.outcome === WebhookDeliveryOutcome.DELIVERED) {
        toast(ToastKind.SUCCESS, t.local_api_webhook_test_sent(), {
          description: t.local_api_webhook_test_delivered(),
        });
      } else {
        toast(ToastKind.ERROR, t.local_api_webhook_test_failed(), {
          description: t.local_api_webhook_test_failed_hint(),
        });
      }
    } catch (e: unknown) {
      failureToast(e);
    } finally {
      testingWebhookId = null;
    }
  };

  const confirmRegenerate = async (): Promise<void> => {
    const webhook = regeneratingWebhook;

    if (!webhook) {
      return;
    }

    regeneratingBusy = true;

    try {
      regeneratedSecret = (await regenerateWebhookSecret(webhook.id)).secret;
      regeneratingWebhook = null;
    } catch (e: unknown) {
      failureToast(e);
    } finally {
      regeneratingBusy = false;
    }
  };

  const confirmDelete = async (): Promise<void> => {
    const deleted = deletingWebhook;

    if (!deleted) {
      return;
    }

    deletingBusy = true;

    try {
      await deleteWebhook(deleted.id);
      webhooks = (webhooks ?? []).filter((webhook) => webhook.id !== deleted.id);
      deletingWebhook = null;
    } catch (e: unknown) {
      failureToast(e);
    } finally {
      deletingBusy = false;
    }
  };

  const openDeliveries = async (webhook: WebhookViewType): Promise<void> => {
    deliveries = null;
    deliveriesProblem = null;
    deliveriesFor = webhook;

    try {
      deliveries = await fetchWebhookDeliveries(webhook.id);
    } catch (e: unknown) {
      deliveriesProblem = toApiError(e).code;
    }
  };
</script>

{#snippet logs()}<ErrorLogsLink accountId={null} />{/snippet}

{#snippet docsAction()}
  <ExternalButton
    url={docsUrl}
    label={t.settings_local_api_docs()}
    variant={ButtonVariant.OUTLINE}
    size={ButtonSize.SM}
    icon={IconName.FILE}
  />
{/snippet}

{#snippet tokenActions()}
  <TextButton
    icon={IconName.PLUS}
    label={t.local_api_new_token()}
    disabled={false}
    variant={ButtonVariant.DEFAULT}
    size={ButtonSize.SM}
    type={ButtonType.BUTTON}
    onclick={openNewToken}
  />
{/snippet}

{#snippet webhookActions()}
  <TextButton
    icon={IconName.PLUS}
    label={t.local_api_new_webhook()}
    disabled={false}
    variant={ButtonVariant.DEFAULT}
    size={ButtonSize.SM}
    type={ButtonType.BUTTON}
    onclick={openNewWebhook}
  />
{/snippet}

{#snippet copyField(id: string, label: string, secret: string)}
  <FormField {id} {label}>
    <div class="flex gap-2">
      <Input {id} class="font-mono" readonly value={secret} />
      <CopyButton
        text={() => secret}
        label={t.common_copy()}
        copiedLabel={t.common_copied()}
        layout={CopyLayout.ICON}
        size={ButtonSize.MD}
      />
    </div>
  </FormField>
{/snippet}

<Panel
  title={t.settings_local_api()}
  description={t.settings_local_api_hint()}
  actions={docsAction}
>
  <div class="flex flex-col gap-4">
    <Panel title={t.local_api_address()}>
      {#if desktop}
        <div class="flex flex-col gap-3">
          <Setting
            title={t.local_api_enabled()}
            description={t.local_api_enabled_hint()}
            checked={localApi?.enabled ?? false}
            disabled={server === null || closing || opening}
            onchange={(on) => (on ? openPortDialog() : void closePort())}
          />
          {#if localApi?.enabled && server?.problem !== undefined && !portDialogOpen}
            <!-- ! Its fix, choosing a port again, is a button only while the port is open: the
                 warning carries it itself. -->
            <Notice
              tone={NoticeTone.WARNING}
              text={problemText(server.problem, localApi.port)}
              after={server.problem === LocalApiServerProblem.PORT_OUT_OF_RANGE ? undefined : logs}
            >
              {#snippet actions()}
                <ActionButton
                  icon={IconName.EDIT}
                  label={t.local_api_change_port()}
                  busyLabel={t.common_opening()}
                  busy={opening}
                  disabled={closing}
                  variant={ButtonVariant.OUTLINE}
                  size={ButtonSize.SM}
                  type={ButtonType.BUTTON}
                  onclick={openPortDialog}
                />
              {/snippet}
            </Notice>
          {/if}
          {#if server?.running}
            {#each server.urls as url, index (url)}
              {@render copyField(`local-api-address-${index}`, t.local_api_address(), url)}
            {/each}
            <div>
              <ActionButton
                icon={IconName.EDIT}
                label={t.local_api_change_port()}
                busyLabel={t.common_opening()}
                busy={opening}
                disabled={closing}
                variant={ButtonVariant.OUTLINE}
                size={ButtonSize.SM}
                type={ButtonType.BUTTON}
                onclick={openPortDialog}
              />
            </div>
          {/if}
        </div>
      {:else}
        <div class="flex flex-col gap-3">
          <Setting
            title={t.local_api_enabled()}
            description={t.local_api_enabled_hint()}
            checked={localApi?.enabled ?? false}
            disabled={localApi === undefined || switching}
            onchange={(on) => void switchServerApi(on)}
          />
          {#if localApi?.enabled}
            <p class="text-hint text-muted-foreground">{t.local_api_address_server_hint()}</p>
            {@render copyField("local-api-address", t.local_api_address(), DASHBOARD_ADDRESS)}
          {/if}
        </div>
      {/if}
    </Panel>

    <Panel title={t.local_api_tokens_title()} actions={tokenActions}>
      {#if tokensProblem}
        <FailedState
          title={t.local_api_tokens_load_failed()}
          code={tokensProblem}
          onretry={loadTokens}
        />
      {:else if tokens === null}
        <LoadingSkeleton rows={2} />
      {:else if tokens.length === 0}
        <EmptyState
          icon={IconName.LOCK}
          title={t.local_api_tokens_empty()}
          text={t.local_api_tokens_empty_hint()}
        />
      {:else}
        <List>
          {#each tokens as token (token.id)}
            <ListRow
              title={token.name}
              subtitle={token.preset
                ? PRESET_LABELS[token.preset]()
                : token.permissions.map(permissionId).join(", ")}
              details={tokenDetails(token)}
              muted={expired(token)}
            >
              {#snippet badges()}
                {#if expired(token)}
                  <Badge text={t.local_api_token_expired()} meaning={BadgeMeaning.ERROR} />
                {/if}
              {/snippet}
              {#snippet trailing()}
                <IconButton
                  icon={IconName.TRASH}
                  label={t.local_api_revoke_token()}
                  busy={false}
                  disabled={false}
                  variant={ButtonVariant.DANGER_GHOST}
                  size={ButtonSize.SM}
                  onclick={() => (revokingToken = token)}
                />
              {/snippet}
            </ListRow>
          {/each}
        </List>
      {/if}
    </Panel>

    <Panel title={t.local_api_webhooks_title()} actions={webhookActions}>
      {#if webhooksProblem}
        <FailedState
          title={t.local_api_webhooks_load_failed()}
          code={webhooksProblem}
          onretry={loadWebhooks}
        />
      {:else if webhooks === null}
        <LoadingSkeleton rows={2} />
      {:else if webhooks.length === 0}
        <EmptyState
          icon={IconName.WEBHOOK}
          title={t.local_api_webhooks_empty()}
          text={t.local_api_webhooks_empty_hint()}
        />
      {:else}
        <List>
          {#each webhooks as webhook (webhook.id)}
            <ListRow
              title={hostOf(webhook.url)}
              subtitle={eventsSummary(webhook.events)}
              onopen={() => openDeliveries(webhook)}
              muted={!webhook.enabled}
            >
              {#snippet trailing()}
                <Toggle
                  checked={webhook.enabled}
                  disabled={busyWebhookId === webhook.id}
                  label={t.local_api_webhook_enabled()}
                  onchange={() => toggleWebhook(webhook)}
                />
                <IconButton
                  icon={IconName.ZAP}
                  label={t.local_api_webhook_test()}
                  busy={testingWebhookId === webhook.id}
                  disabled={!webhook.enabled}
                  variant={ButtonVariant.OUTLINE}
                  size={ButtonSize.SM}
                  onclick={() => runTest(webhook)}
                />
                <IconButton
                  icon={IconName.LOCK}
                  label={t.local_api_webhook_regenerate_secret()}
                  busy={false}
                  disabled={false}
                  variant={ButtonVariant.OUTLINE}
                  size={ButtonSize.SM}
                  onclick={() => (regeneratingWebhook = webhook)}
                />
                <IconButton
                  icon={IconName.TRASH}
                  label={t.local_api_webhook_delete()}
                  busy={false}
                  disabled={false}
                  variant={ButtonVariant.DANGER_GHOST}
                  size={ButtonSize.SM}
                  onclick={() => (deletingWebhook = webhook)}
                />
              {/snippet}
            </ListRow>
          {/each}
        </List>
      {/if}
    </Panel>
  </div>
</Panel>

<Dialog
  open={newTokenOpen}
  title={t.local_api_new_token()}
  wide={false}
  dismissible={true}
  dirty={tokenDirty}
  busy={creatingToken}
  closeLabel={t.common_close()}
  onclose={() => (newTokenOpen = false)}
>
  <form
    class="flex flex-col gap-3"
    onsubmit={(event) => {
      event.preventDefault();

      if (tokenReady) {
        void submitNewToken();
      }
    }}
  >
    <FormField id="token-name" label={t.local_api_token_name()}>
      <Input id="token-name" bind:value={tokenName} required />
    </FormField>
    <FormField id="token-preset" label={t.local_api_token_permissions()}>
      <Select
        id="token-preset"
        value={tokenChoice}
        options={choiceOptions}
        label={t.local_api_token_permissions()}
        align={MenuAlign.LEFT}
        onchange={(value) => (tokenChoice = value)}
      />
    </FormField>
    {#if tokenChoice === CUSTOM}
      <PermissionPicker
        permissions={tokenPermissions}
        label={t.local_api_token_permissions()}
        onchange={(selected) => (tokenPermissions = selected)}
      />
    {/if}
    <FormField id="token-expiry" label={t.local_api_token_expiry()}>
      <Select
        id="token-expiry"
        value={tokenExpiry}
        options={expiryOptions}
        label={t.local_api_token_expiry()}
        align={MenuAlign.LEFT}
        onchange={(value) => (tokenExpiry = value)}
      />
    </FormField>
    <FormField
      id="token-allowlist"
      label={t.local_api_token_allowlist()}
      hint={t.local_api_token_allowlist_hint()}
    >
      <Input id="token-allowlist" bind:value={tokenAllowlist} placeholder="192.168.1.0/24" />
    </FormField>
  </form>
  {#snippet footer()}
    <ActionButton
      icon={IconName.PLUS}
      label={t.local_api_create_token()}
      busyLabel={t.local_api_creating()}
      busy={creatingToken}
      disabled={!tokenReady}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      onclick={submitNewToken}
    />
  {/snippet}
</Dialog>

<SecretDialog
  secret={createdTokenSecret}
  title={t.local_api_token_created_title()}
  id="token-secret"
  label={t.local_api_token_secret_label()}
  hint={t.local_api_token_created_hint()}
  onclose={() => (createdTokenSecret = null)}
/>

<ConfirmDialog
  open={revokingToken !== null}
  title={t.local_api_revoke_token_title()}
  text={revokingToken ? t.local_api_revoke_token_confirm({ name: strong(revokingToken.name) }) : ""}
  confirmLabel={t.local_api_revoke_token()}
  busyLabel={t.local_api_revoking()}
  confirmIcon={IconName.TRASH}
  confirmVariant={ButtonVariant.DANGER}
  busy={revokingBusy}
  onconfirm={confirmRevoke}
  oncancel={() => (revokingToken = null)}
/>

<Dialog
  open={newWebhookOpen}
  title={t.local_api_new_webhook()}
  wide={false}
  dismissible={true}
  dirty={webhookDirty}
  busy={creatingWebhook}
  closeLabel={t.common_close()}
  onclose={() => (newWebhookOpen = false)}
>
  <form
    class="flex flex-col gap-3"
    onsubmit={(event) => {
      event.preventDefault();

      if (webhookReady) {
        void submitNewWebhook();
      }
    }}
  >
    <FormField id="webhook-url" label={t.local_api_webhook_url()}>
      <Input
        id="webhook-url"
        type="url"
        bind:value={webhookUrl}
        required
        placeholder="https://example.com/hook"
      />
    </FormField>
    <FormField id="webhook-events" label={t.local_api_webhook_events()}>
      <MultiSelect
        values={webhookEvents}
        options={eventOptions}
        label={t.local_api_webhook_events()}
        allLabel={t.journal_types_all()}
        noneLabel={t.journal_types_none()}
        countLabel={(count) => t.journal_types_count({ typeCount: strong(count) })}
        align={MenuAlign.LEFT}
        onchange={(values) => (webhookEvents = values)}
      />
    </FormField>
    <Setting
      title={t.local_api_webhook_allow_private()}
      checked={webhookAllowPrivate}
      disabled={false}
      onchange={(value) => (webhookAllowPrivate = value)}
    />
  </form>
  {#snippet footer()}
    <ActionButton
      icon={IconName.PLUS}
      label={t.local_api_create_webhook()}
      busyLabel={t.local_api_creating()}
      busy={creatingWebhook}
      disabled={!webhookReady}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      onclick={submitNewWebhook}
    />
  {/snippet}
</Dialog>

<SecretDialog
  secret={createdWebhookSecret}
  title={t.local_api_webhook_created_title()}
  id="webhook-secret"
  label={t.local_api_webhook_secret_label()}
  hint={t.local_api_webhook_created_hint()}
  onclose={() => (createdWebhookSecret = null)}
/>

<SecretDialog
  secret={regeneratedSecret}
  title={t.local_api_webhook_secret_regenerated_title()}
  id="webhook-secret-regenerated"
  label={t.local_api_webhook_secret_label()}
  hint={t.local_api_webhook_created_hint()}
  onclose={() => (regeneratedSecret = null)}
/>

<ConfirmDialog
  open={deletingWebhook !== null}
  title={t.local_api_webhook_delete_title()}
  text={deletingWebhook
    ? t.local_api_webhook_delete_confirm({ host: strong(hostOf(deletingWebhook.url)) })
    : ""}
  confirmLabel={t.local_api_webhook_delete()}
  busyLabel={t.common_deleting()}
  confirmIcon={IconName.TRASH}
  confirmVariant={ButtonVariant.DANGER}
  busy={deletingBusy}
  onconfirm={confirmDelete}
  oncancel={() => (deletingWebhook = null)}
/>

<ConfirmDialog
  open={regeneratingWebhook !== null}
  title={t.local_api_webhook_regenerate_secret()}
  text={regeneratingWebhook
    ? t.local_api_webhook_regenerate_confirm({ host: strong(hostOf(regeneratingWebhook.url)) })
    : ""}
  confirmLabel={t.local_api_webhook_regenerate_secret()}
  busyLabel={t.local_api_webhook_regenerating()}
  confirmIcon={IconName.LOCK}
  confirmVariant={ButtonVariant.DANGER}
  busy={regeneratingBusy}
  onconfirm={confirmRegenerate}
  oncancel={() => (regeneratingWebhook = null)}
/>

<Dialog
  open={deliveriesFor !== null}
  title={t.local_api_webhook_deliveries()}
  wide={false}
  dismissible={true}
  dirty={false}
  busy={false}
  closeLabel={t.common_close()}
  onclose={() => (deliveriesFor = null)}
>
  {#if deliveriesFor}
    <p class="text-hint break-all text-muted-foreground">{deliveriesFor.url}</p>
  {/if}
  {#if deliveriesProblem}
    <FailedState
      title={t.local_api_deliveries_load_failed()}
      code={deliveriesProblem}
      onretry={() => deliveriesFor && openDeliveries(deliveriesFor)}
    />
  {:else if deliveries === null}
    <LoadingSkeleton rows={3} />
  {:else if deliveries.length === 0}
    <p class="text-hint text-muted-foreground">{t.local_api_webhook_no_deliveries()}</p>
  {:else}
    <ul class="flex flex-col gap-2">
      {#each deliveries as delivery (delivery.at + delivery.event)}
        <li class="flex items-center justify-between gap-2 text-sm">
          <span class="flex min-w-0 flex-col">
            <span class="truncate font-medium">
              {eventLabel(delivery.event)}
            </span>
            <span class="text-hint text-muted-foreground">
              <Value text={relativeTime(delivery.at, ticker.now)} />
            </span>
            {#if delivery.detail}
              <span class="text-hint break-all text-muted-foreground">{delivery.detail}</span>
            {/if}
          </span>
          <Badge
            text={DELIVERY_LABELS[delivery.outcome]()}
            meaning={DELIVERY_MEANINGS[delivery.outcome]}
          />
        </li>
      {/each}
    </ul>
  {/if}
</Dialog>

<Dialog
  open={portDialogOpen}
  title={t.local_api_enabled()}
  wide={false}
  dismissible={true}
  dirty={portDirty}
  busy={opening}
  closeLabel={t.common_close()}
  onclose={() => (portDialogOpen = false)}
>
  <form
    class="flex flex-col gap-3"
    onsubmit={(event) => {
      event.preventDefault();
      void openPort();
    }}
  >
    <FormField
      id="local-api-port"
      label={t.local_api_port()}
      hint={server
        ? t.local_api_port_hint({ min: strong(server.port_min), max: strong(server.port_max) })
        : undefined}
      error={portProblem !== null && portValue !== null
        ? problemText(portProblem, portValue)
        : undefined}
    >
      <Input
        id="local-api-port"
        type="number"
        inputmode="numeric"
        min={server?.port_min}
        max={server?.port_max}
        bind:value={portValue}
        oninput={() => (portProblem = null)}
        required
      />
    </FormField>
    <ChoiceCards
      value={portReach}
      choices={reachChoices}
      label={t.local_api_reach()}
      vertical={true}
      onchange={(value) => {
        portReach = value;
        portProblem = null;
      }}
    />
  </form>
  {#snippet footer()}
    <ActionButton
      icon={IconName.CHECK}
      label={t.local_api_open_port()}
      busyLabel={t.common_opening()}
      busy={opening}
      disabled={!portValid}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      onclick={openPort}
    />
  {/snippet}
</Dialog>
