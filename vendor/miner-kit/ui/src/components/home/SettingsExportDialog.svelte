<script lang="ts">
  import { accountName } from "../../lib/accounts/account-name";
  import {
    SETTINGS_PARTS,
    settingsFile,
    settingsFileName,
    type SettingsPart,
  } from "../../lib/accounts/settings-file";
  import { settingsPartLabel } from "../../lib/accounts/settings-part-labels";
  import { saveAccountSettingsFile } from "../../lib/api/client";
  import { isTauri } from "../../lib/api/tauri";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { peopleMarkers } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { app } from "../../lib/state/app.svelte";
  import { ToastKind } from "../../lib/state/state.constants";
  import { failureToast, toast } from "../../lib/state/toasts";
  import { accountPerson, code } from "../../lib/text.utils";
  import ActionButton from "../ui/ActionButton.svelte";
  import CheckList from "../ui/CheckList.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import Setting from "../ui/Setting.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";

  type SettingsExportDialogPropsType = {
    open: boolean;
    accounts: AccountSnapshotType[];
    onclose: () => void;
  };

  let { open, accounts, onclose }: SettingsExportDialogPropsType = $props();

  const all = $derived(app.snapshot?.accounts ?? []);
  let picked = $state<string[] | null>(null);
  let parts = $state<readonly SettingsPart[]>(SETTINGS_PARTS);
  let saving = $state(false);

  const selected = $derived(picked ?? accounts.map((a) => a.id));

  const close = (): void => {
    picked = null;
    parts = SETTINGS_PARTS;
    onclose();
  };

  const save = async (): Promise<void> => {
    const now = new Date();
    const name = settingsFileName(now);
    const chosen = all.filter((a) => selected.includes(a.id));

    saving = true;

    try {
      const path = await saveAccountSettingsFile(
        JSON.stringify(settingsFile(chosen, parts, now), null, 2),
        name,
      );

      if (path) {
        toast(ToastKind.SUCCESS, t.home_export_title(), {
          description: t.export_saved_to({ path: code(path) }),
        });
      } else if (!isTauri()) {
        toast(ToastKind.SUCCESS, t.home_export_title(), {
          description: t.home_export_detail({
            account: peopleMarkers(0, chosen.length),
            file: code(name),
          }),
          people: chosen.map(accountPerson),
        });
      } else {
        return;
      }

      close();
    } catch (e: unknown) {
      failureToast(e);
    } finally {
      saving = false;
    }
  };
</script>

<Dialog
  {open}
  title={t.home_export_dialog()}
  wide={false}
  dismissible={true}
  dirty={false}
  busy={saving}
  closeLabel={t.common_close()}
  onclose={close}
>
  <div class="flex flex-col gap-4">
    <CheckList
      items={all.map((a) => ({
        value: a.id,
        label: accountName(a),
        image: a.avatar_url,
        hint: "",
        channel: null,
      }))}
      {selected}
      label={t.bulk_accounts()}
      allLabel={t.common_select_all()}
      noneLabel={t.common_select_none()}
      empty=""
      onchange={(value) => (picked = value)}
    />
    <div class="flex flex-col" role="group" aria-label={t.home_export_sections()}>
      <span class="text-hint font-medium">{t.home_export_sections()}</span>
      {#each SETTINGS_PARTS as part (part)}
        <Setting
          title={settingsPartLabel(part)}
          checked={parts.includes(part)}
          disabled={false}
          onchange={(on) =>
            (parts = SETTINGS_PARTS.filter((other) =>
              other === part ? on : parts.includes(other),
            ))}
        />
      {/each}
    </div>
    <p class="text-hint text-muted-foreground">{t.home_export_hint()}</p>
  </div>
  {#snippet footer()}
    <TextButton
      label={t.common_cancel()}
      icon={IconName.X}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={saving}
      onclick={close}
    />
    <ActionButton
      icon={IconName.ARROW_DOWN_TO_LINE}
      label={t.home_export_action()}
      widest={[]}
      busyLabel={t.export_csv_downloading()}
      busy={saving}
      disabled={selected.length === 0 || parts.length === 0}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      onclick={save}
    />
  {/snippet}
</Dialog>
