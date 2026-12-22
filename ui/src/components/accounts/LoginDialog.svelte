<script lang="ts">
  import type { Snippet } from "svelte";

  import {
    kickSignedIn,
    forgetKickLoginPending,
    recallKickLoginPending,
    rememberKickLoginPending,
  } from "../../lib/accounts/kick-login-dialog.utils";
  import { armKickLogin, disarmKickLogin } from "../../platform/client";
  import { basePath } from "../../lib/api/http";
  import { isTauri } from "../../lib/api/tauri";
  import { CORE_LIMITS } from "../../lib/bindings/CoreLimitsCurrent";
  import { CommandName } from "../../lib/bindings/CommandName";
  import { ImportTokensFlowStatus } from "../../lib/bindings/ImportTokensFlowStatus";
  import { describeError, toApiError } from "../../lib/errors/errors.utils";
  import { ErrorApiMessage } from "../../lib/bindings/ErrorApiMessage";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { account, app } from "../../lib/state/app.svelte";
  import { refresh, run } from "../../lib/state/session";
  import { openLink } from "../../lib/state/toasts";
  import TextButton from "../ui/TextButton.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { IconName } from "../../lib/icons.constants";
  import ImportTokensDialog from "./ImportTokensDialog.svelte";
  import KickLoginBridge from "./KickLoginBridge.svelte";
  import { handoffUrl, PROTOCOL_VERSION } from "../../../../miner-connect/protocol/handoff";
  import { KICK_PROVIDER } from "../../../../miner-connect/protocol/providers/kick";
  import SetupWizard from "./SetupWizard.svelte";
  import SignInResult from "./SignInResult.svelte";

  let armedHere = $state(false);
  let configuring = $state(false);
  let bridgeArming = $state(false);
  let bridgeError = $state<string | null>(null);
  // ! The page is HTTPS but the miner behind it is reached over plain HTTP (a proxy in between
  // that does not say so): its server refused to open a session.
  let plainBehind = $state(false);
  let pasting = $state(true);
  let wasOpen = false;

  // ! Where Miner Connect sends the session: the desktop app's own local server, or this
  // dashboard's address with the path a reverse proxy serves it under.
  const minerOrigin = (): string =>
    isTauri()
      ? KICK_PROVIDER.desktopMinerUrl
      : window.location.origin + basePath.replace(/\/$/u, "");

  // ! « Add with Miner Connect »: a one-time session, then kick.com with it in the address,
  // which only the extension reads. Its end comes from this browser's own clock, the one the
  // extension checks it against. Marked as armed here only once the arm call has cleared the
  // previous sign-in's mark, or that one would read as done.
  const connect = async (): Promise<void> => {
    bridgeArming = true;
    bridgeError = null;

    try {
      const { nonce } = await armKickLogin();
      const expiresAt = Date.now() + CORE_LIMITS.kick_login_session_minutes * 60_000;

      armedHere = true;
      configuring = false;
      rememberKickLoginPending({ expiresAt });
      void openLink(
        handoffUrl(KICK_PROVIDER, { origin: minerOrigin(), nonce, expiresAt, v: PROTOCOL_VERSION }),
      );
      await refresh();

      if (!app.loginDialog) {
        void disarmKickLogin();
      }
    } catch (e: unknown) {
      if (toApiError(e).code === ErrorApiMessage.HTTPS_REQUIRED) {
        plainBehind = true;
      } else {
        bridgeError = describeError(e);
      }
    } finally {
      bridgeArming = false;
    }
  };

  $effect(() => {
    if (!app.loginDialog) {
      wasOpen = false;

      return;
    }

    if (wasOpen) {
      return;
    }

    wasOpen = true;
    armedHere = recallKickLoginPending(Date.now()) !== null;
    configuring = false;
    bridgeError = null;
    plainBehind = false;
  });

  // ! A sign-in Miner Connect was still finishing when this page loaded: the dialog opens again,
  // as it was, once the miner has answered.
  let pendingChecked = false;

  $effect(() => {
    if (pendingChecked || !app.snapshot) {
      return;
    }

    pendingChecked = true;

    if (recallKickLoginPending(Date.now())) {
      app.loginDialog = true;
    }
  });

  const signedIn = $derived(app.snapshot ? kickSignedIn(app.snapshot.kick_login, armedHere) : null);
  const signedInAccount = $derived(signedIn ? account(signedIn.accountId) : null);
  const newBridgeAccount = $derived(configuring && !signedIn?.refreshed ? signedInAccount : null);

  let finishing = $state(false);
  let connecting = $state(false);
  let wizardDirty = $state(false);
  let importDirty = $state(false);
  let importBusy = $state(false);
  // ! Each step's own footer binds its own snippet variable: `footer` below picks the one
  // for whichever branch is actually showing, by the same `newBridgeAccount` condition as
  // the content itself, so a branch switch can never leave the other's stale teardown (or a
  // mount/cleanup ordering race between the two) clobbering what should be shown.
  let wizardActions = $state<Snippet>();
  let resultActions = $state<Snippet>();
  let importActions = $state<Snippet>();
  let importFlowId = $state<string | null>(null);
  let importWizardOpen = $state(false);

  const close = (): void => {
    app.loginDialog = false;
    forgetKickLoginPending();

    if (armedHere && signedIn === null) {
      void disarmKickLogin();
    }

    // ! A running flow is cancelled, a settled one dismissed: one command
    // per close, never both for the same flow.
    if (importFlowId !== null && app.snapshot?.import?.flow_id === importFlowId) {
      const command =
        app.snapshot.import.status === ImportTokensFlowStatus.RUNNING
          ? CommandName.CANCEL_IMPORT_TOKENS
          : CommandName.DISMISS_IMPORT_TOKENS;

      void run({ command });
    }
  };
</script>

{#snippet lockedActions()}
  <TextButton
    label={t.common_close()}
    icon={IconName.X}
    variant={ButtonVariant.PRIMARY}
    size={ButtonSize.MD}
    type={ButtonType.BUTTON}
    disabled={false}
    onclick={close}
  />
{/snippet}

<Dialog
  open={app.loginDialog}
  title={newBridgeAccount || importWizardOpen ? t.login_setup_title() : t.accounts_add()}
  wide={true}
  class={pasting && !signedInAccount ? "sm:max-w-4xl" : undefined}
  dismissible={true}
  dirty={wizardDirty || importDirty}
  busy={finishing || connecting || importBusy}
  closeLabel={t.common_close()}
  onclose={close}
  footer={!app.snapshot?.vault.unlocked
    ? lockedActions
    : newBridgeAccount
      ? wizardActions
      : signedInAccount
        ? resultActions
        : importActions}
>
  {#if !app.snapshot?.vault.unlocked}
    <p class="text-hint text-muted-foreground">{t.login_vault_locked()}</p>
  {:else if newBridgeAccount}
    <SetupWizard
      accounts={[newBridgeAccount]}
      fresh={true}
      onclose={close}
      bind:finishing
      bind:dirty={wizardDirty}
      bind:actions={wizardActions}
    />
  {:else if signedIn && signedInAccount}
    <SignInResult
      account={signedInAccount}
      refreshed={signedIn.refreshed}
      bind:actions={resultActions}
      onclose={close}
      onconfigure={signedIn.refreshed ? undefined : () => (configuring = true)}
    />
  {:else}
    <!-- ! The two ways in side by side when there is room, as the sites' sign-in page: Miner
    Connect, then the token Cookie-Editor copies, pasted. Past the first paste step, the paste
    flow alone. -->
    <div class="@container">
      <div
        class={pasting
          ? "grid gap-6 @2xl:grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)] @2xl:gap-5"
          : "flex flex-col gap-4"}
      >
        {#if pasting}
          <section aria-label={t.login_connect_title()}>
            <KickLoginBridge
              armed={app.snapshot.kick_login.armed}
              deadline={app.snapshot.kick_login.deadline ?? null}
              arming={bridgeArming}
              error={bridgeError}
              {plainBehind}
              onconnect={() => void connect()}
              bind:busy={connecting}
            />
          </section>
          <!-- ! Between the two ways, « or » in the middle of a line across when they stack, down
          when side by side, as the sites' sign-in page draws it. -->
          <div
            class="flex items-center gap-3 text-xs text-muted-foreground @2xl:flex-col"
            role="separator"
            data-ways-separator
          >
            <span class="h-px flex-1 bg-border @2xl:h-auto @2xl:w-px"></span>
            <span>{t.login_ways_or()}</span>
            <span class="h-px flex-1 bg-border @2xl:h-auto @2xl:w-px"></span>
          </div>
        {/if}
        <section class="flex flex-col gap-3" aria-label={t.login_cookie_editor_title()}>
          {#if pasting}
            <h3 class="text-sm font-semibold">{t.login_cookie_editor_title()}</h3>
          {/if}
          <ImportTokensDialog
            onclose={close}
            bind:finishing
            bind:actions={importActions}
            bind:flowId={importFlowId}
            bind:wizardOpen={importWizardOpen}
            bind:pasting
            bind:dirty={importDirty}
            bind:busy={importBusy}
          />
        </section>
      </div>
    </div>
  {/if}
</Dialog>
