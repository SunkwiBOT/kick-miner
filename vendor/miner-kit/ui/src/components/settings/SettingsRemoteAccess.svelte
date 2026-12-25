<script lang="ts">
  import { renderSVG } from "uqr";

  import {
    fetchRemoteAccessStatus,
    startRemoteAccess,
    stopRemoteAccess,
  } from "../../lib/api/client";
  import { RemoteAccessMethod } from "../../lib/bindings/RemoteAccessMethod";
  import { RemoteAccessProblem } from "../../lib/bindings/RemoteAccessProblem";
  import type { RemoteAccessStatusType } from "../../lib/bindings/RemoteAccessStatusType";
  import type { ErrorApiMessage } from "../../lib/bindings/ErrorApiMessage";
  import { toApiError } from "../../lib/errors/errors.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { strong } from "../../lib/text.utils";
  import { failureToast } from "../../lib/state/toasts";
  import ActionButton from "../ui/ActionButton.svelte";
  import Badge from "../ui/Badge.svelte";
  import CopyButton from "../ui/CopyButton.svelte";
  import FormField from "../ui/FormField.svelte";
  import Notice from "../ui/Notice.svelte";
  import LoadingSkeleton from "../ui/LoadingSkeleton.svelte";
  import Panel from "../ui/Panel.svelte";
  import ErrorLogsLink from "../ui/ErrorLogsLink.svelte";
  import FailedState from "../ui/FailedState.svelte";
  import SecretInput from "../ui/SecretInput.svelte";
  import Select from "../ui/Select.svelte";
  import { Input } from "$lib/components/ui/input";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { CopyLayout, NoticeTone } from "../ui/ui.constants";
  import { IconName } from "../../lib/icons.constants";
  import { MenuAlign } from "../ui/menu.constants";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import { ActivityPace, startActivityTimer } from "../../lib/state/activity.svelte";

  const STATUS_REFRESH_MS = 10_000;

  const PROBLEM_LABELS: Record<RemoteAccessProblem, (minChars: number) => string> = {
    [RemoteAccessProblem.PASSWORD_TOO_SHORT]: (minChars) =>
      t.remote_access_password_hint({ minChars: strong(minChars) }),
    [RemoteAccessProblem.CLOUDFLARED_FAILED]: () => t.remote_access_problem_cloudflared_failed(),
    [RemoteAccessProblem.TAILSCALE_UNAVAILABLE]: () =>
      t.remote_access_problem_tailscale_unavailable(),
    [RemoteAccessProblem.TAILSCALE_NO_ADDRESS]: () =>
      t.remote_access_problem_tailscale_no_address(),
    [RemoteAccessProblem.SERVER_FAILED]: () => t.remote_access_problem_server_failed(),
  };

  const methodOptions = $derived([
    {
      value: RemoteAccessMethod.CLOUDFLARE_QUICK_TUNNEL,
      label: t.remote_access_method_cloudflare(),
    },
    { value: RemoteAccessMethod.TAILSCALE, label: t.remote_access_method_tailscale() },
  ]);

  let status = $state<RemoteAccessStatusType | null>(null);
  let method = $state<RemoteAccessMethod>(RemoteAccessMethod.CLOUDFLARE_QUICK_TUNNEL);
  let password = $state("");
  let busy = $state(false);
  const qrSvg = $derived(status?.url ? renderSVG(status.url, { border: 1, ecc: "M" }) : "");

  let problem = $state<ErrorApiMessage | null>(null);

  const load = async (): Promise<void> => {
    try {
      status = await fetchRemoteAccessStatus();
      problem = null;
    } catch (e: unknown) {
      problem = toApiError(e).code;
    }
  };

  $effect(() => {
    void load();
  });

  const running = $derived(status !== null && status.method !== undefined);
  // ! A tunnel can end on its own: while one runs, or while the state is unknown, the panel
  // asks again.
  const watching = $derived(status === null || running);

  $effect(() => {
    if (!watching) {
      return;
    }

    return startActivityTimer(
      STATUS_REFRESH_MS,
      () => {
        if (!busy) {
          void load();
        }
      },
      ActivityPace.REFRESH,
    );
  });

  const minChars = $derived(status?.password_min_chars ?? 0);
  const available = (choice: RemoteAccessMethod): boolean =>
    status !== null &&
    (choice === RemoteAccessMethod.CLOUDFLARE_QUICK_TUNNEL
      ? status.cloudflared_available
      : status.tailscale_available);
  const toolMissing = $derived(status !== null && !available(method));

  // ! The method a problem of `failing` leaves: named as the other fix while it can run here.
  const OTHER_METHOD: Record<RemoteAccessMethod, RemoteAccessMethod> = {
    [RemoteAccessMethod.CLOUDFLARE_QUICK_TUNNEL]: RemoteAccessMethod.TAILSCALE,
    [RemoteAccessMethod.TAILSCALE]: RemoteAccessMethod.CLOUDFLARE_QUICK_TUNNEL,
  };

  const PROBLEM_METHODS: Partial<Record<RemoteAccessProblem, RemoteAccessMethod>> = {
    [RemoteAccessProblem.CLOUDFLARED_FAILED]: RemoteAccessMethod.CLOUDFLARE_QUICK_TUNNEL,
    [RemoteAccessProblem.TAILSCALE_UNAVAILABLE]: RemoteAccessMethod.TAILSCALE,
    [RemoteAccessProblem.TAILSCALE_NO_ADDRESS]: RemoteAccessMethod.TAILSCALE,
  };

  const withOtherMethod = (text: string, failing: RemoteAccessMethod | undefined): string => {
    const other = failing === undefined ? undefined : OTHER_METHOD[failing];

    if (other === undefined || !available(other)) {
      return text;
    }

    const label = methodOptions.find((option) => option.value === other)?.label ?? "";

    return `${text} ${t.remote_access_other_method({
      method: strong(label),
      field: strong(t.remote_access_method()),
    })}`;
  };

  const run = async (action: () => Promise<RemoteAccessStatusType>): Promise<void> => {
    busy = true;

    try {
      status = await action();
    } catch (e: unknown) {
      failureToast(e);
    } finally {
      busy = false;
    }
  };
</script>

{#snippet logs()}<ErrorLogsLink accountId={null} />{/snippet}

<Panel title={t.settings_remote_access()} description={t.settings_remote_access_hint()}>
  {#snippet actions()}
    {#if status}
      <Badge
        text={running ? t.remote_access_on() : t.remote_access_off()}
        meaning={running ? BadgeMeaning.ACTIVE : BadgeMeaning.OFF}
        icon={IconName.GLOBE}
      />
    {/if}
  {/snippet}

  <div class="flex flex-col gap-3">
    {#if status === null && problem}
      <FailedState title={t.remote_access_load_failed()} code={problem} onretry={load} />
    {:else if status === null}
      <LoadingSkeleton rows={3} />
    {/if}
    {#if status?.problem}
      <Notice
        tone={NoticeTone.DANGER}
        text={withOtherMethod(
          PROBLEM_LABELS[status.problem](minChars),
          running ? undefined : PROBLEM_METHODS[status.problem],
        )}
        after={status.problem === RemoteAccessProblem.PASSWORD_TOO_SHORT ? undefined : logs}
      />
    {/if}
    {#if status && !running}
      <FormField id="remote-access-method" label={t.remote_access_method()}>
        <Select
          id="remote-access-method"
          value={method}
          options={methodOptions}
          label={t.remote_access_method()}
          align={MenuAlign.LEFT}
          onchange={(value) => (method = value)}
        />
      </FormField>
      {#if toolMissing}
        <Notice
          tone={NoticeTone.WARNING}
          text={withOtherMethod(
            method === RemoteAccessMethod.CLOUDFLARE_QUICK_TUNNEL
              ? t.remote_access_cloudflared_missing()
              : t.remote_access_tailscale_missing(),
            method,
          )}
        >
          {#snippet actions()}
            <ActionButton
              icon={IconName.REFRESH}
              label={t.common_retry()}
              busyLabel={t.common_testing()}
              {busy}
              disabled={false}
              variant={ButtonVariant.OUTLINE}
              size={ButtonSize.SM}
              type={ButtonType.BUTTON}
              onclick={() => void load()}
            />
          {/snippet}
        </Notice>
      {/if}
      <FormField
        id="remote-access-password"
        label={t.auth_title()}
        hint={t.remote_access_password_hint({ minChars: strong(minChars) })}
      >
        <SecretInput
          id="remote-access-password"
          bind:value={password}
          autocomplete="new-password"
        />
      </FormField>
      <div class="flex justify-end">
        <ActionButton
          icon={IconName.PLAY}
          label={t.remote_access_start()}
          busyLabel={t.remote_access_starting()}
          {busy}
          disabled={toolMissing || [...password].length < minChars}
          variant={ButtonVariant.PRIMARY}
          size={ButtonSize.MD}
          type={ButtonType.BUTTON}
          onclick={() => run(() => startRemoteAccess(method, password))}
        />
      </div>
    {:else if status?.url}
      <FormField id="remote-access-url" label={t.remote_access_address()}>
        <div class="flex gap-2">
          <Input id="remote-access-url" class="font-mono" readonly value={status.url} />
          <CopyButton
            text={() => status?.url ?? ""}
            label={t.common_copy()}
            copiedLabel={t.common_copied()}
            layout={CopyLayout.ICON}
            size={ButtonSize.MD}
          />
        </div>
      </FormField>
      <div class="flex flex-col items-center gap-1.5">
        <div class="size-48 rounded-lg bg-white p-1 select-none" role="img" aria-label={status.url}>
          {@html qrSvg}
        </div>
        <p class="text-hint text-muted-foreground">{t.remote_access_qr_hint()}</p>
      </div>
      <div class="flex justify-end">
        <ActionButton
          icon={IconName.PAUSE}
          label={t.remote_access_stop()}
          busyLabel={t.remote_access_stopping()}
          {busy}
          disabled={false}
          variant={ButtonVariant.OUTLINE}
          size={ButtonSize.MD}
          type={ButtonType.BUTTON}
          onclick={() => run(stopRemoteAccess)}
        />
      </div>
    {/if}
  </div>
</Panel>
