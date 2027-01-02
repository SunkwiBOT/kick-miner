<script lang="ts">
  import type { Snippet } from "svelte";

  import { ACCOUNT_TOKEN_STORES } from "../../lib/browsers/account-token.constants";
  import { COOKIE_EDITOR_STORES } from "../../lib/browsers/cookie-editor.constants";
  import { KICK_SESSION_COOKIE } from "../../lib/browsers/kick-session.constants";
  import { CommandName } from "../../lib/bindings/CommandName";
  import { ImportTokensFlowStatus } from "../../lib/bindings/ImportTokensFlowStatus";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { app } from "../../lib/state/app.svelte";
  import { run } from "../../lib/state/session";
  import { code, strong } from "../../lib/text.utils";
  import CookieEditorGuide from "../guide/CookieEditorGuide.svelte";
  import TokenExtensionGuide from "../guide/TokenExtensionGuide.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import ImportTokensDialog from "./ImportTokensDialog.svelte";
  import TokenWay from "./TokenWay.svelte";

  let pasting = $state(true);
  let finishing = $state(false);
  let importDirty = $state(false);
  let importBusy = $state(false);
  let importActions = $state<Snippet>();
  let importFlowId = $state<string | null>(null);
  let importWizardOpen = $state(false);

  const close = (): void => {
    app.loginDialog = false;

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

  const importFile = (): void => {
    close();
    app.importDialog = true;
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
  title={importWizardOpen ? t.login_setup_title() : t.accounts_add()}
  wide={true}
  class={pasting ? "sm:max-w-4xl" : undefined}
  dismissible={true}
  dirty={importDirty}
  busy={finishing || importBusy}
  closeLabel={t.common_close()}
  onclose={close}
  footer={app.snapshot?.vault.unlocked ? importActions : lockedActions}
>
  {#if !app.snapshot?.vault.unlocked}
    <p class="text-hint text-muted-foreground">{t.login_vault_locked()}</p>
  {:else}
    <!-- ! The two ways to copy the token, side by side when there is room, above the one field it is
    pasted in. Past the first paste step, the paste flow alone. -->
    <div class="@container flex flex-col gap-6">
      {#if pasting}
        <div class="grid gap-6 @2xl:grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)] @2xl:gap-5">
          <TokenWay
            title={t.login_account_token_title()}
            intro={t.login_account_token_intro({ copy: strong(t.extension_copy()) })}
            stores={ACCOUNT_TOKEN_STORES}
            recommended={true}
          >
            {#snippet guide()}<TokenExtensionGuide />{/snippet}
          </TokenWay>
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
          <TokenWay
            title={t.login_cookie_editor_title()}
            intro={t.cookie_tutorial_intro({ cookie: code(KICK_SESSION_COOKIE) })}
            stores={COOKIE_EDITOR_STORES}
          >
            {#snippet guide()}<CookieEditorGuide />{/snippet}
          </TokenWay>
        </div>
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
      {#if pasting}
        <div class="border-t pt-4">
          <TextButton
            label={t.accounts_file_import()}
            icon={IconName.UPLOAD}
            variant={ButtonVariant.OUTLINE}
            size={ButtonSize.MD}
            type={ButtonType.BUTTON}
            disabled={false}
            class="w-full"
            onclick={importFile}
          />
        </div>
      {/if}
    </div>
  {/if}
</Dialog>
