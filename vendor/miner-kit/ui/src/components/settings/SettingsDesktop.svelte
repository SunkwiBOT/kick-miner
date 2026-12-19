<script lang="ts">
  import { openDataDirectory } from "../../lib/api/client";
  import { CloseAction } from "../../lib/bindings/CloseAction";
  import type { GlobalSettingsType } from "../../lib/bindings/GlobalSettingsType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { app } from "../../lib/state/app.svelte";
  import FolderField from "../ui/FolderField.svelte";
  import FormField from "../ui/FormField.svelte";
  import Panel from "../ui/Panel.svelte";
  import Select from "../ui/Select.svelte";
  import Setting from "../ui/Setting.svelte";
  import { MenuAlign } from "../ui/menu.constants";

  type SettingsDesktopPropsType = {
    draft: GlobalSettingsType;
    autostart: boolean;
  };

  let { draft = $bindable(), autostart = $bindable() }: SettingsDesktopPropsType = $props();

  const closeActions = $derived([
    { value: CloseAction.ASK, label: t.close_ask() },
    { value: CloseAction.QUIT, label: t.close_quit_title(), description: t.close_quit_text() },
    { value: CloseAction.TRAY, label: t.close_tray_title(), description: t.close_tray_text() },
  ]);
</script>

<Panel title={t.settings_desktop()}>
  <FormField id="close-action" label={t.settings_close_action()}>
    <Select
      id="close-action"
      value={draft.close_action}
      options={closeActions}
      label={t.settings_close_action()}
      align={MenuAlign.LEFT}
      onchange={(value) => (draft.close_action = value)}
    />
  </FormField>
  <div>
    <Setting
      title={t.settings_autostart()}
      checked={autostart}
      disabled={false}
      onchange={(value) => (autostart = value)}
    />
    <Setting
      title={t.settings_start_minimized()}
      description={t.settings_start_minimized_hint()}
      checked={draft.start_minimized}
      disabled={false}
      onchange={(value) => (draft.start_minimized = value)}
    />
  </div>
  {#if app.info}
    <FolderField
      id="data-dir"
      label={t.settings_data_folder()}
      hint={t.settings_data_folder_hint()}
      path={app.info.data_dir}
      open={openDataDirectory}
    />
  {/if}
</Panel>
