<script lang="ts">
  import type { AccountSettingsType } from "../../lib/bindings/AccountSettingsType";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { personMarker } from "../../lib/text.utils";
  import { changedWhenSaved, settingsCopied } from "../../lib/state/bulk.svelte";
  import { updateAccountSettings } from "../../lib/state/account-settings.svelte";
  import { app } from "../../lib/state/app.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import FormField from "../ui/FormField.svelte";
  import Select from "../ui/Select.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { IconName } from "../../lib/icons.constants";
  import { MenuAlign } from "../ui/menu.constants";
  import { copyFarmSettings } from "../../platform/farm";

  // ! « Copy the Drops settings from another account »: the channel points' own copy is the
  // channel import's « From an account ».
  type CopyFromDialogPropsType = {
    open: boolean;
    account: AccountSnapshotType;
    onclose: () => void;
  };

  let { open, account, onclose }: CopyFromDialogPropsType = $props();

  const others = $derived((app.snapshot?.accounts ?? []).filter((a) => a.id !== account.id));
  let fromId = $state<string | null>(null);
  const from = $derived(others.find((a) => a.id === fromId) ?? others[0] ?? null);

  const options = $derived(
    others.map((a) => ({ value: a.id, label: a.display_name, image: a.avatar_url })),
  );

  const copy = (): void => {
    if (!from) {
      return;
    }

    const source = { name: from.display_name, avatar: from.avatar_url, channel: null };
    const copied = $state.snapshot(from.settings);

    const take = (settings: AccountSettingsType): void => copyFarmSettings(settings, copied);

    void changedWhenSaved(
      updateAccountSettings(account.id, take),
      account.id,
      settingsCopied(true, source),
      take,
    );
    onclose();
  };
</script>

<Dialog
  {open}
  title={t.copy_drops_title()}
  wide={false}
  dismissible={true}
  dirty={false}
  busy={false}
  closeLabel={t.common_close()}
  {onclose}
>
  {#if others.length === 0}
    <p class="text-hint text-muted-foreground">{t.import_no_account()}</p>
  {:else}
    <FormField
      id="copy-from"
      label={t.import_from()}
      hint={t.copy_drops_hint({ account: personMarker(0) })}
      people={[{ name: account.display_name, avatar: account.avatar_url, channel: null }]}
    >
      <Select
        id="copy-from"
        value={from?.id ?? ""}
        {options}
        label={t.import_from()}
        align={MenuAlign.LEFT}
        searchable={true}
        onchange={(value) => (fromId = value)}
      />
    </FormField>
  {/if}
  {#snippet footer()}
    <TextButton
      label={t.common_cancel()}
      icon={IconName.X}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={onclose}
    />
    <TextButton
      label={t.common_copy()}
      icon={IconName.COPY}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={!from}
      onclick={copy}
    />
  {/snippet}
</Dialog>
