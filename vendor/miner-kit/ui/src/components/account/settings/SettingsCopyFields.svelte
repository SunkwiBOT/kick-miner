<script lang="ts">
  import { accountOptions } from "../../../lib/accounts/account-filter.utils";
  import type { SettingsCopyType } from "../../../lib/accounts/settings-copy";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { strong } from "../../../lib/text.utils";
  import FormField from "../../ui/FormField.svelte";
  import Select from "../../ui/Select.svelte";
  import Setting from "../../ui/Setting.svelte";
  import { MenuAlign } from "../../ui/menu.constants";

  // ! The account copied from, and what is copied: an account's settings and the Home's « Apply an
  // account's settings » ask the same.
  type SettingsCopyFieldsPropsType = {
    id: string;
    accounts: AccountSnapshotType[];
    source: AccountSnapshotType | null;
    parts: SettingsCopyType;
    onsource: (id: string) => void;
  };

  let {
    id,
    accounts,
    source,
    parts = $bindable(),
    onsource,
  }: SettingsCopyFieldsPropsType = $props();
</script>

<FormField {id} label={t.import_from()}>
  <Select
    {id}
    value={source?.id ?? ""}
    options={accountOptions(accounts)}
    label={t.import_from()}
    align={MenuAlign.LEFT}
    searchable={true}
    onchange={onsource}
  />
</FormField>
<div class="flex flex-col" role="group" aria-label={t.home_apply_sections()}>
  <span class="text-hint font-medium">{t.home_apply_sections()}</span>
  <Setting
    title={t.nav_account_drops()}
    checked={parts.drops}
    disabled={false}
    onchange={(drops) => (parts = { ...parts, drops })}
  />
  <Setting
    title={t.nav_account_channel_points()}
    description={source?.settings.channel_points.follow_sync.enabled
      ? t.follow_sync_copy_note({ setting: strong(t.follow_sync_title()) })
      : undefined}
    checked={parts.points}
    disabled={false}
    onchange={(points) => (parts = { ...parts, points })}
  />
</div>
