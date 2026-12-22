<script lang="ts">
  import { openDataDirectory } from "../../lib/api/client";
  import { CloseAction } from "../../lib/bindings/CloseAction";
  import type { GlobalSettingsType } from "../../lib/bindings/GlobalSettingsType";
  import { formatPercent } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { app } from "../../lib/state/app.svelte";
  import { SCALE_SHORTCUT_KEYS, ScaleShortcut } from "../../lib/state/interface-scale";
  import { coreLimits } from "../../lib/state/limits";
  import FolderField from "../ui/FolderField.svelte";
  import FormField from "../ui/FormField.svelte";
  import KeyCombo from "../ui/KeyCombo.svelte";
  import { COMMAND_KEY, namedKey } from "../ui/keys.constants";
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

  const scales = $derived(
    coreLimits().interface_scales.map((value) => ({ value, label: formatPercent(value) })),
  );

  const SHORTCUT_LABELS: Record<ScaleShortcut, () => string> = {
    [ScaleShortcut.BIGGER]: () => t.interface_scale_bigger(),
    [ScaleShortcut.SMALLER]: () => t.interface_scale_smaller(),
    [ScaleShortcut.RESET]: () => t.interface_scale_reset(),
  };

  const modifier = navigator.userAgent.includes("Mac") ? COMMAND_KEY : namedKey("Ctrl");
</script>

<Panel title={t.settings_desktop()}>
  <div class="flex flex-col gap-2">
    <FormField
      id="interface-scale"
      label={t.settings_interface_scale()}
      hint={t.settings_interface_scale_hint()}
    >
      <Select
        id="interface-scale"
        value={draft.interface_scale}
        options={scales}
        label={t.settings_interface_scale()}
        align={MenuAlign.LEFT}
        onchange={(value) => (draft.interface_scale = value)}
      />
    </FormField>
    <ul
      class="m-0 flex list-none flex-wrap items-center gap-x-4 gap-y-1.5 p-0 text-hint text-muted-foreground"
      data-scale-shortcuts
    >
      {#each Object.values(ScaleShortcut) as shortcut (shortcut)}
        <li class="inline-flex items-center gap-1.5">
          <KeyCombo keys={[modifier, namedKey(SCALE_SHORTCUT_KEYS[shortcut])]} />
          {SHORTCUT_LABELS[shortcut]()}
        </li>
      {/each}
    </ul>
  </div>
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
