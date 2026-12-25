<script lang="ts">
  import { Input } from "$lib/components/ui/input";
  import { AccountConnectionKind } from "../../lib/bindings/AccountConnectionKind";
  import { CommandName } from "../../lib/bindings/CommandName";
  import type { AccountConnectionType } from "../../lib/bindings/AccountConnectionType";
  import type { SnapshotType } from "../../lib/bindings/SnapshotType";
  import { isSignedIn } from "../../lib/site-account/site-account.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { siteHost, siteProfileUrl, siteStatsUrl } from "../../lib/site-account/site.utils";
  import { app } from "../../lib/state/app.svelte";
  import { AccountSettingsSection } from "../../lib/state/routes.constants";
  import { openSetting } from "../../lib/state/section-spy.svelte";
  import { Page } from "../../lib/state/state.constants";
  import { run } from "../../lib/state/session";
  import { linkMarker, strong } from "../../lib/text.utils";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import Avatar from "../ui/Avatar.svelte";
  import Badge from "../ui/Badge.svelte";
  import ConfirmDialog from "../ui/ConfirmDialog.svelte";
  import ExternalButton from "../ui/ExternalButton.svelte";
  import FormField from "../ui/FormField.svelte";
  import Panel from "../ui/Panel.svelte";
  import RichText from "../ui/RichText.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import TextLink from "../ui/TextLink.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { LinkMark, LinkSize, LinkTone } from "../ui/link.constants";
  import { AvatarSize } from "../ui/picture.constants";
  import CatalogueCadence from "../site-account/CatalogueCadence.svelte";

  // ! `nameDraft`: the miner's name being typed, `null` while the field shows the stored one (a
  // rename from the site then shows at once); the page saves it with its bar.
  type SettingsAccountPropsType = { snapshot: SnapshotType; nameDraft: string | null };

  let { snapshot, nameDraft = $bindable() }: SettingsAccountPropsType = $props();

  type ConnectionBadgeType = { text: string; meaning: BadgeMeaning; icon: IconName };

  const connectionBadge = (connection: AccountConnectionType): ConnectionBadgeType | null => {
    // ! The tag read as its enum, so every kind is answered.
    switch (connection.type as AccountConnectionKind) {
      case AccountConnectionKind.CONNECTED:
        return {
          text: t.account_state_connected(),
          meaning: BadgeMeaning.ACTIVE,
          icon: IconName.CIRCLE_CHECK,
        };
      case AccountConnectionKind.UNREACHABLE:
        return {
          text: t.account_state_unreachable(),
          meaning: BadgeMeaning.ATTENTION,
          icon: IconName.CLOUD_OFF,
        };
      case AccountConnectionKind.REVOKED:
        return {
          text: t.account_state_disconnected(),
          meaning: BadgeMeaning.ERROR,
          icon: IconName.ALERT,
        };
      case AccountConnectionKind.SIGNED_OUT:
        return {
          text: t.account_state_signed_out(),
          meaning: BadgeMeaning.OFF,
          icon: IconName.LOGOUT,
        };
      case AccountConnectionKind.UNAVAILABLE:
        return null;
    }
  };

  const view = $derived(snapshot.site_account);
  // ! Each account has its own switch: the link goes to the one last looked at.
  const listed = $derived(
    snapshot.accounts.find((account) => account.id === app.selectedAccount) ?? snapshot.accounts[0],
  );

  const openSync = (): void =>
    openSetting(Page.ACCOUNT_SETTINGS, AccountSettingsSection.ACCOUNT, "sync_account", listed.id);
  const signedIn = $derived(isSignedIn(view.connection));
  const badge = $derived(connectionBadge(view.connection));
  const domain = $derived(strong(siteHost()));

  let confirmingSignOut = $state(false);
  let signingOut = $state(false);

  const storedName = $derived(view.miner_name.name ?? "");
  const defaultName = $derived(view.miner_name.default_name ?? "");
  const nameHint = $derived(
    defaultName
      ? `${t.settings_miner_name_hint({ domain })} ${t.settings_miner_name_default({ name: strong(defaultName) })}`
      : t.settings_miner_name_hint({ domain }),
  );

  const signOut = async (): Promise<void> => {
    signingOut = true;

    if (await run({ command: CommandName.SIGN_OUT_ACCOUNT }, t.account_signed_out())) {
      confirmingSignOut = false;
    }

    signingOut = false;
  };
</script>

<Panel title={t.settings_account_title()}>
  {#snippet actions()}
    {#if badge}<Badge text={badge.text} meaning={badge.meaning} icon={badge.icon} />{/if}
  {/snippet}
  {#if signedIn}
    <div class="flex flex-wrap items-center gap-3" data-account-profile>
      {#if view.profile}
        <Avatar
          url={view.profile.avatar_url}
          name={view.profile.display_name}
          size={AvatarSize.MD}
        />
      {/if}
      <div class="flex min-w-0 flex-col items-start gap-0.5">
        {#if view.profile}
          <span class="max-w-full truncate text-sm font-semibold">{view.profile.display_name}</span>
        {/if}
        <TextLink
          text={t.settings_account_edit_profile()}
          target={{ url: siteProfileUrl(), mark: LinkMark.END }}
          size={LinkSize.SM}
          tone={LinkTone.MUTED}
        />
      </div>
      <TextButton
        label={t.account_sign_out()}
        icon={IconName.LOGOUT}
        variant={ButtonVariant.DANGER_GHOST}
        size={ButtonSize.MD}
        type={ButtonType.BUTTON}
        disabled={false}
        class="ml-auto"
        onclick={() => (confirmingSignOut = true)}
      />
    </div>
  {:else}
    <!-- ! The catalogue's pace sits under the sentence, beside the button: no empty line between them. -->
    <div class="flex flex-wrap items-center gap-3">
      <div class="flex min-w-0 flex-1 flex-col gap-1 text-hint text-muted-foreground">
        <p><RichText text={t.settings_account_signed_out_text({ domain })} /></p>
        <p><CatalogueCadence /></p>
      </div>
      <TextButton
        label={t.account_sign_in()}
        icon={IconName.LOG_IN}
        variant={ButtonVariant.PRIMARY}
        size={ButtonSize.MD}
        type={ButtonType.BUTTON}
        disabled={view.connection.type === AccountConnectionKind.UNAVAILABLE}
        onclick={() => (app.accountDialog = true)}
      />
    </div>
  {/if}
  {#if signedIn}<p class="text-hint text-muted-foreground"><CatalogueCadence /></p>{/if}
  <div class="border-t pt-4" data-miner-name>
    <FormField id="miner-name" label={t.settings_miner_name()} hint={nameHint}>
      <Input
        id="miner-name"
        autocomplete="off"
        maxlength={view.miner_name.max_length}
        placeholder={defaultName}
        bind:value={() => nameDraft ?? storedName, (value) => (nameDraft = value)}
      />
    </FormField>
  </div>
  <p class="border-t pt-4 text-hint text-muted-foreground" data-account-sent>
    <RichText
      text={t.settings_account_sent_hint({
        setting: listed ? linkMarker(0) : strong(t.account_sync_account()),
      })}
      links={[{ label: t.account_sync_account(), open: openSync, control: true }]}
    />
  </p>
  <!-- ! Sent stats are deleted on the site only, never from the app: this opens the account's page there. -->
  <div class="flex flex-wrap items-center gap-3 border-t pt-4" data-account-manage>
    <p class="min-w-64 flex-1 text-hint text-muted-foreground">
      <RichText text={t.settings_account_manage_hint({ domain })} />
    </p>
    <ExternalButton
      url={siteStatsUrl()}
      label={t.settings_account_manage({ domain: siteHost() })}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      icon={IconName.CHART}
    />
  </div>
</Panel>

<ConfirmDialog
  open={confirmingSignOut}
  title={t.account_sign_out_title()}
  text={t.account_sign_out_text({ domain })}
  confirmLabel={t.account_sign_out()}
  busyLabel={t.account_signing_out()}
  confirmIcon={IconName.LOGOUT}
  confirmVariant={ButtonVariant.DANGER}
  busy={signingOut}
  onconfirm={signOut}
  oncancel={() => (confirmingSignOut = false)}
/>
