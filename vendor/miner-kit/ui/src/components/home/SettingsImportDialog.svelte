<script lang="ts">
  import { accountName } from "../../lib/accounts/account-name";
  import { app } from "../../lib/state/app.svelte";
  import {
    planSettingsImport,
    SettingsFileProblem,
    type SettingsImportPlanType,
  } from "../../lib/accounts/settings-file";
  import { settingsPartLabel } from "../../lib/accounts/settings-part-labels";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { listAll } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { updateAccountSettings } from "../../lib/state/account-settings.svelte";
  import { announceChange, settingsImported } from "../../lib/state/bulk.svelte";
  import { code, strong } from "../../lib/text.utils";
  import ActionButton from "../ui/ActionButton.svelte";
  import CheckList from "../ui/CheckList.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import Notice from "../ui/Notice.svelte";
  import RichText from "../ui/RichText.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { NoticeTone } from "../ui/ui.constants";

  // ! A settings file read onto the accounts chosen on the Home: each target shows where its
  // settings come from, or that it has nothing to change, before anything is saved.
  type SettingsImportDialogPropsType = {
    open: boolean;
    accounts: AccountSnapshotType[];
    onclose: () => void;
  };

  let { open, accounts, onclose }: SettingsImportDialogPropsType = $props();

  const PROBLEMS: Record<SettingsFileProblem, () => string> = {
    [SettingsFileProblem.NOT_JSON]: () => t.home_import_not_json(),
    [SettingsFileProblem.NOT_OURS]: () => t.home_import_not_ours(),
    [SettingsFileProblem.DAMAGED]: () => t.home_import_damaged(),
  };

  let input = $state<HTMLInputElement>();
  let fileName = $state("");
  let text = $state("");
  let picked = $state<string[] | null>(null);
  let applying = $state(false);

  const plan = $derived<SettingsImportPlanType | null>(
    text && app.snapshot ? planSettingsImport(text, accounts, app.snapshot.new_streamer) : null,
  );
  const rows = $derived(plan && plan.problem === null ? plan.rows : []);
  const selected = $derived(
    picked ?? rows.filter((row) => row.changes).map((row) => row.account.id),
  );

  const close = (): void => {
    fileName = "";
    text = "";
    picked = null;
    onclose();
  };

  const read = async (file: File | undefined): Promise<void> => {
    if (!file) {
      return;
    }

    fileName = file.name;
    picked = null;
    text = await file.text();
  };

  const apply = async (): Promise<void> => {
    const chosen = rows.filter((row) => selected.includes(row.account.id));

    applying = true;

    const saved = await Promise.all(
      chosen.map((row) =>
        updateAccountSettings(row.account.id, (settings) => Object.assign(settings, row.settings)),
      ),
    );
    const sources = chosen.filter((_, index) => saved[index]).map((row) => row.account.id);

    applying = false;

    if (sources.length > 0) {
      announceChange(sources, settingsImported);
    }

    close();
  };
</script>

<Dialog
  {open}
  title={t.home_import_title()}
  wide={false}
  dismissible={true}
  dirty={text !== ""}
  busy={applying}
  closeLabel={t.common_close()}
  onclose={close}
>
  <div class="flex flex-col gap-3 text-hint">
    <p class="text-muted-foreground">
      <RichText text={t.home_import_hint({ exportLabel: strong(t.home_bulk_export()) })} />
    </p>
    <div class="flex flex-wrap items-center gap-2">
      <input
        bind:this={input}
        class="hidden"
        type="file"
        accept="application/json,.json"
        onchange={(event) => void read(event.currentTarget.files?.[0])}
      />
      <TextButton
        label={t.home_import_choose()}
        icon={IconName.UPLOAD}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.MD}
        type={ButtonType.BUTTON}
        disabled={applying}
        onclick={() => input?.click()}
      />
      {#if fileName}<RichText text={code(fileName)} />{/if}
    </div>
    {#if plan?.problem}
      <Notice tone={NoticeTone.DANGER} text={PROBLEMS[plan.problem]()} />
    {:else if plan}
      <p class="text-muted-foreground" data-import-parts>
        <RichText
          text={t.home_import_parts({
            parts: listAll(plan.parts.map((part) => strong(settingsPartLabel(part)))),
          })}
        />
      </p>
      <CheckList
        items={rows.map((row) => ({
          value: row.account.id,
          label: accountName(row.account),
          image: row.account.avatar_url,
          hint: row.changes
            ? t.home_import_from({ account: strong(row.source) })
            : t.bulk_nothing_to_change(),
          channel: null,
          disabled: !row.changes,
        }))}
        {selected}
        label={t.bulk_accounts()}
        allLabel={t.common_select_all()}
        noneLabel={t.common_select_none()}
        empty={t.home_import_no_match()}
        onchange={(value) => (picked = value)}
      />
      {#if plan.skipped.length > 0}
        <p class="text-muted-foreground">
          <RichText text={t.home_import_skipped({ names: listAll(plan.skipped.map(strong)) })} />
        </p>
      {/if}
    {/if}
  </div>
  {#snippet footer()}
    <TextButton
      label={t.common_cancel()}
      icon={IconName.X}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={applying}
      onclick={close}
    />
    <ActionButton
      icon={IconName.CHECK}
      label={t.bulk_apply({ changeCount: strong(selected.length) })}
      widest={[t.bulk_apply({ changeCount: strong(rows.length) })]}
      busyLabel={t.bulk_applying()}
      busy={applying}
      disabled={selected.length === 0}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      onclick={apply}
    />
  {/snippet}
</Dialog>
