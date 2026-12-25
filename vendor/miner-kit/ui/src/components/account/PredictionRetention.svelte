<script lang="ts">
  import { HistoryRetention } from "../../lib/bindings/HistoryRetention";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { app } from "../../lib/state/app.svelte";
  import { AccountSettingRow } from "../../lib/state/routes.constants";
  import { strong } from "../../lib/text.utils";
  import { RETENTION_LABELS, RETENTION_OPTIONS } from "../settings/settings.constants";
  import FormField from "../ui/FormField.svelte";
  import Notice from "../ui/Notice.svelte";
  import Select from "../ui/Select.svelte";
  import { MenuAlign } from "../ui/menu.constants";
  import { NoticeTone } from "../ui/ui.constants";

  // ! How long an account keeps its predictions: the Journal's own time until another is chosen. A
  // shorter one says what it erases before it is saved.
  type PredictionRetentionPropsType = {
    value: HistoryRetention | null | undefined;
    saved: HistoryRetention | null | undefined;
    onchange: (value: HistoryRetention | null) => void;
  };

  let { value, saved, onchange }: PredictionRetentionPropsType = $props();

  const JOURNAL = "JOURNAL";

  const journal = $derived(app.snapshot?.settings.history_retention ?? HistoryRetention.UNLIMITED);
  const kept = $derived(value ?? journal);
  const erases = $derived(
    RETENTION_OPTIONS.indexOf(kept) < RETENTION_OPTIONS.indexOf(saved ?? journal),
  );

  const options = $derived([
    {
      value: JOURNAL,
      label: t.account_points_prediction_retention_journal({
        duration: RETENTION_LABELS[journal](),
      }),
    },
    ...RETENTION_OPTIONS.map((one) => ({ value: one, label: RETENTION_LABELS[one]() })),
  ]);
</script>

<div
  class="flex flex-col gap-2 pt-1"
  data-setting-row={AccountSettingRow.PREDICTION_RETENTION}
  data-spotlight-item
>
  <FormField id="prediction-retention" label={t.account_points_prediction_retention()}>
    <Select
      id="prediction-retention"
      value={value ?? JOURNAL}
      {options}
      label={t.account_points_prediction_retention()}
      align={MenuAlign.LEFT}
      onchange={(chosen) => onchange(RETENTION_OPTIONS.find((one) => one === chosen) ?? null)}
    />
  </FormField>
  {#if erases}
    <Notice
      tone={NoticeTone.WARNING}
      text={t.account_points_prediction_retention_erases({
        duration: strong(RETENTION_LABELS[kept]()),
      })}
    />
  {/if}
</div>
