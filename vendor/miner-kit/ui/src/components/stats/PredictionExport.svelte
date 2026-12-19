<script lang="ts">
  import { exportPredictionsToFile } from "../../lib/api/client";
  import { ExportFormat } from "../../lib/bindings/ExportFormat";
  import { describeError } from "../../lib/errors/errors.utils";
  import { number } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { ToastKind } from "../../lib/state/state.constants";
  import { toast } from "../../lib/state/toasts";
  import { code, strong } from "../../lib/text.utils";
  import ExportMenu from "../ui/ExportMenu.svelte";
  import type { StatsActionPropsType } from "./stats.types";
  import { periodRange } from "./stats.utils";

  // ! The page's own filters (the selected accounts, the shown period) govern the export. Whether
  // some account's history is off is told by the notice above the page (`PredictionHistoryNotice`).
  let { accountIds, period }: StatsActionPropsType = $props();

  let exporting = $state(false);

  const exportPredictions = async (format: ExportFormat): Promise<void> => {
    exporting = true;

    try {
      const { since, until } = periodRange(period, Date.now());
      const filename = `predictions-${new Date().toISOString().slice(0, 10)}.${format.toLowerCase()}`;
      const result = await exportPredictionsToFile(
        { account_ids: accountIds, channels: undefined, since, until, format },
        filename,
      );

      if (!result) {
        return;
      }

      if (result.predictions === 0) {
        toast(ToastKind.INFO, t.predictions_export_empty());
      } else if (result.truncated) {
        toast(ToastKind.INFO, t.predictions_export_truncated_title(), {
          description: t.predictions_export_truncated({
            predictionCount: strong(number(result.predictions)),
          }),
        });
      }

      if (result.path) {
        toast(ToastKind.SUCCESS, t.export_csv_saved(), {
          description: t.export_saved_to({ path: code(result.path) }),
        });
      }
    } catch (e: unknown) {
      toast(ToastKind.ERROR, t.action_failed(), { description: describeError(e) });
    } finally {
      exporting = false;
    }
  };
</script>

<ExportMenu label={t.predictions_export_button} busy={exporting} onexport={exportPredictions} />
