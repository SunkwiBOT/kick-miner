<script lang="ts">
  import type { GlobalSettingsType } from "../../lib/bindings/GlobalSettingsType";
  import { languageOptions, t } from "../../lib/i18n/i18n.svelte";
  import FormField from "../ui/FormField.svelte";
  import Panel from "../ui/Panel.svelte";
  import Select from "../ui/Select.svelte";
  import ThemeField from "../../platform/ThemeField.svelte";
  import { MenuAlign } from "../ui/menu.constants";
  import { RETENTION_LABELS, RETENTION_OPTIONS } from "./settings.constants";

  type SettingsGeneralPropsType = {
    draft: GlobalSettingsType;
  };

  let { draft = $bindable() }: SettingsGeneralPropsType = $props();

  const languages = $derived(languageOptions());

  const retentions = $derived(
    RETENTION_OPTIONS.map((value) => ({ value, label: RETENTION_LABELS[value]() })),
  );
</script>

<Panel title={t.settings_general()}>
  <div class="grid gap-3">
    <FormField id="set-lang" label={t.settings_language()}>
      <Select
        id="set-lang"
        value={draft.language}
        options={languages}
        label={t.settings_language()}
        align={MenuAlign.LEFT}
        onchange={(language) => (draft.language = language)}
      />
    </FormField>
    <ThemeField bind:draft />
    <FormField id="set-retention" label={t.settings_history_retention()}>
      <Select
        id="set-retention"
        value={draft.history_retention}
        options={retentions}
        label={t.settings_history_retention()}
        align={MenuAlign.LEFT}
        onchange={(value) => (draft.history_retention = value)}
      />
    </FormField>
  </div>
</Panel>
