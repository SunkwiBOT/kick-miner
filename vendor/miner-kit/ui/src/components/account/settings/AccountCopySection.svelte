<script lang="ts">
  import {
    copySettings,
    EVERY_SETTING,
    nothingCopied,
    type SettingsCopyType,
  } from "../../../lib/accounts/settings-copy";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { app } from "../../../lib/state/app.svelte";
  import { accountPerson, personMarker } from "../../../lib/text.utils";
  import ConfirmDialog from "../../ui/ConfirmDialog.svelte";
  import Panel from "../../ui/Panel.svelte";
  import RichText from "../../ui/RichText.svelte";
  import TextButton from "../../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import SettingsCopyFields from "./SettingsCopyFields.svelte";

  type AccountCopySectionPropsType = { account: AccountSnapshotType };

  let { account }: AccountCopySectionPropsType = $props();

  const others = $derived((app.snapshot?.accounts ?? []).filter((a) => a.id !== account.id));
  let sourceId = $state<string | null>(null);
  const source = $derived(others.find((a) => a.id === sourceId) ?? others[0] ?? null);
  let parts = $state<SettingsCopyType>(EVERY_SETTING);
  let asking = $state(false);
  let copying = $state(false);

  const refusal = $derived(
    source === null
      ? t.import_no_account()
      : nothingCopied(parts)
        ? t.settings_copy_nothing()
        : undefined,
  );

  const replaced = $derived.by(() => {
    const names = { account: personMarker(0), source: personMarker(1) };

    return [
      parts.drops ? t.settings_copy_confirm_drops(names) : "",
      parts.points ? t.settings_copy_confirm_points(names) : "",
    ]
      .join(" ")
      .trim();
  });

  const copy = async (): Promise<void> => {
    if (source) {
      copying = true;
      await copySettings(source, [account], parts);
      copying = false;
      asking = false;
    }
  };
</script>

<Panel title={t.settings_copy_title()}>
  <div class="flex flex-col gap-4" data-settings-copy>
    <p class="text-hint text-muted-foreground">
      <RichText
        text={t.home_apply_hint({ account: personMarker(0) })}
        people={[accountPerson(account)]}
      />
    </p>
    {#if source}
      <SettingsCopyFields
        id="settings-copy-from"
        accounts={others}
        {source}
        bind:parts
        onsource={(id) => (sourceId = id)}
      />
    {/if}
    <div>
      <TextButton
        label={t.common_copy()}
        icon={IconName.COPY}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.MD}
        type={ButtonType.BUTTON}
        disabled={false}
        reason={refusal}
        onclick={() => (asking = true)}
      />
    </div>
  </div>
</Panel>

<ConfirmDialog
  open={asking}
  title={t.settings_copy_confirm_title()}
  text={replaced}
  people={source ? [accountPerson(account), accountPerson(source)] : []}
  confirmLabel={t.common_copy()}
  busyLabel={t.common_saving()}
  confirmIcon={IconName.COPY}
  confirmVariant={ButtonVariant.PRIMARY}
  busy={copying}
  onconfirm={copy}
  oncancel={() => (asking = false)}
/>
