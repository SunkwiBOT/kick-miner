<script lang="ts">
  import type { AccountSettingsType } from "../../lib/bindings/AccountSettingsType";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { peopleMarkers } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { app } from "../../lib/state/app.svelte";
  import { allSettingsCopied, changeAccounts, settingsCopied } from "../../lib/state/bulk.svelte";
  import { strong, type TextPersonType } from "../../lib/text.utils";
  import { copyFarmSettings } from "../../platform/farm";
  import Dialog from "../ui/Dialog.svelte";
  import FormField from "../ui/FormField.svelte";
  import RichText from "../ui/RichText.svelte";
  import Select from "../ui/Select.svelte";
  import Setting from "../ui/Setting.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { MenuAlign } from "../ui/menu.constants";

  // ! One account's Drops and channel points settings copied onto the accounts chosen on the
  // Home, as « Copy from another account » does for one.
  type ApplySettingsDialogPropsType = {
    open: boolean;
    accounts: AccountSnapshotType[];
    onclose: () => void;
  };

  let { open, accounts, onclose }: ApplySettingsDialogPropsType = $props();

  const all = $derived(app.snapshot?.accounts ?? []);
  let sourceId = $state<string | null>(null);
  const source = $derived(
    all.find((a) => a.id === sourceId) ??
      all.find((a) => !accounts.some((chosen) => chosen.id === a.id)) ??
      all[0] ??
      null,
  );
  const targets = $derived(accounts.filter((a) => a.id !== source?.id));
  let drops = $state(true);
  let points = $state(true);

  const person = (a: AccountSnapshotType): TextPersonType => ({
    name: a.display_name,
    avatar: a.avatar_url,
    channel: null,
  });

  const close = (): void => {
    sourceId = null;
    drops = true;
    points = true;
    onclose();
  };

  const apply = (): void => {
    if (!source) {
      return;
    }

    const copied = $state.snapshot(source.settings);
    const copyDrops = drops;
    const copyPoints = points;

    const take = (settings: AccountSettingsType): void => {
      if (copyDrops) {
        copyFarmSettings(settings, copied);
      }

      if (copyPoints) {
        settings.channel_points = structuredClone(copied.channel_points);
      }
    };

    void changeAccounts(
      targets.map((a) => a.id),
      copyDrops && copyPoints
        ? allSettingsCopied(person(source))
        : settingsCopied(copyDrops, person(source)),
      take,
    );
    close();
  };
</script>

<Dialog
  {open}
  title={t.home_apply_title()}
  wide={false}
  dismissible={true}
  dirty={false}
  busy={false}
  closeLabel={t.common_close()}
  onclose={close}
>
  <div class="flex flex-col gap-4">
    <FormField id="apply-from" label={t.import_from()}>
      <Select
        id="apply-from"
        value={source?.id ?? ""}
        options={all.map((a) => ({ value: a.id, label: a.display_name, image: a.avatar_url }))}
        label={t.import_from()}
        align={MenuAlign.LEFT}
        searchable={true}
        onchange={(value) => (sourceId = value)}
      />
    </FormField>
    <div class="flex flex-col" role="group" aria-label={t.home_apply_sections()}>
      <span class="text-hint font-medium">{t.home_apply_sections()}</span>
      <Setting
        title={t.nav_account_drops()}
        checked={drops}
        disabled={false}
        onchange={(value) => (drops = value)}
      />
      <Setting
        title={t.nav_account_channel_points()}
        checked={points}
        disabled={false}
        onchange={(value) => (points = value)}
      />
    </div>
    <p class="text-hint text-muted-foreground">
      {#if targets.length > 0}
        <RichText
          text={t.home_apply_hint({ account: peopleMarkers(0, targets.length) })}
          people={targets.map(person)}
        />
      {:else}
        {t.home_apply_no_target()}
      {/if}
    </p>
  </div>
  {#snippet footer()}
    <TextButton
      label={t.common_cancel()}
      icon={IconName.X}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={close}
    />
    <TextButton
      label={t.bulk_apply({ changeCount: strong(targets.length) })}
      icon={IconName.COPY}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={!source || targets.length === 0 || (!drops && !points)}
      onclick={apply}
    />
  {/snippet}
</Dialog>
