<script lang="ts">
  import { Skeleton } from "$lib/components/ui/skeleton";
  import { downloadLogFile, fetchLogFiles } from "../../lib/api/log-files";
  import type { LogFileType } from "../../lib/bindings/LogFileType";
  import { describeError } from "../../lib/errors/errors.utils";
  import { byteSize } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { strong } from "../../lib/text.utils";
  import { formatShortDateTime } from "../../lib/time/time.utils";
  import Dialog from "../ui/Dialog.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import RetryButton from "../ui/RetryButton.svelte";
  import RichText from "../ui/RichText.svelte";
  import Part from "../ui/Part.svelte";
  import Parts from "../ui/Parts.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";

  type LogFilesDialogPropsType = { open: boolean; onclose: () => void };

  let { open, onclose }: LogFilesDialogPropsType = $props();

  let files = $state<LogFileType[] | null>(null);
  let problem = $state<string | null>(null);
  let attempt = $state(0);

  // ! Read again at each opening: the newest file grows and a new day starts a new one.
  $effect(() => {
    void attempt;

    if (!open) {
      return;
    }

    files = null;
    problem = null;
    fetchLogFiles().then(
      (list) => (files = list),
      (e: unknown) => (problem = describeError(e)),
    );
  });
</script>

<Dialog
  {open}
  title={t.logs_files_title()}
  wide={true}
  dismissible={true}
  dirty={false}
  busy={false}
  closeLabel={t.common_close()}
  {onclose}
>
  <p class="text-hint text-muted-foreground">{t.logs_files_text()}</p>
  {#if problem}
    <EmptyState title={t.logs_files_failed()} text={problem} icon={IconName.ALERT}>
      {#snippet action()}<RetryButton onclick={() => (attempt += 1)} />{/snippet}
    </EmptyState>
  {:else if files === null}
    <ul class="flex flex-col divide-y" aria-hidden="true">
      {#each { length: 3 }, index (index)}
        <li class="flex items-center gap-3 py-2.5">
          <Skeleton class="h-3.5 w-40" />
          <Skeleton class="ml-auto h-8 w-28" />
        </li>
      {/each}
    </ul>
  {:else if files.length === 0}
    <EmptyState text={t.logs_files_empty()} />
  {:else}
    <ul class="flex flex-col divide-y" data-log-files>
      {#each files as file (file.name)}
        <li class="flex flex-wrap items-center gap-x-3 gap-y-1.5 py-2.5">
          <span class="flex min-w-0 flex-1 flex-col">
            <span class="truncate font-mono text-sm">{file.name}</span>
            <Parts class="text-hint text-muted-foreground tabular-nums">
              <Part><RichText text={byteSize(file.size)} /></Part><Part>
                <RichText text={strong(formatShortDateTime(file.modified))} />
              </Part>
            </Parts>
          </span>
          <TextButton
            label={t.logs_files_download()}
            name={t.logs_files_download_named({ file: file.name })}
            icon={IconName.ARROW_DOWN_TO_LINE}
            variant={ButtonVariant.OUTLINE}
            size={ButtonSize.MD}
            type={ButtonType.BUTTON}
            disabled={false}
            onclick={() => downloadLogFile(file.name)}
          />
        </li>
      {/each}
    </ul>
  {/if}
</Dialog>
