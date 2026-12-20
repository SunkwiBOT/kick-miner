<script lang="ts">
  import type { Snippet } from "svelte";

  import { ImportLineStatus, type ResultRowType } from "../../lib/accounts/token-import.utils";
  import { ImportTokenOutcomeKind } from "../../lib/bindings/ImportTokenOutcomeKind";
  import { describeCode } from "../../lib/errors/errors.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { strong } from "../../lib/text.utils";
  import ActionButton from "../ui/ActionButton.svelte";
  import Icon from "../ui/Icon.svelte";
  import RichText from "../ui/RichText.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { TINTED_VALUE_CLASSES } from "../ui/ui.constants";
  import ImportTokenLine from "./ImportTokenLine.svelte";

  type ImportTokensResultStepPropsType = {
    rows: ResultRowType[];
    running: boolean;
    cancelled: boolean;
    importedCount: number;
    checkedCount: number;
    failedCount: number;
    configureCount: number;
    committing: boolean;
    commitError: string | null;
    actions: Snippet | undefined;
    ondismiss: (index: number) => void;
    oncancel: () => void;
    onretry: () => void;
    ondone: () => void;
    onconfigure: () => void;
  };

  let {
    rows,
    running,
    cancelled,
    importedCount,
    checkedCount,
    failedCount,
    configureCount,
    committing,
    commitError,
    actions = $bindable(),
    ondismiss,
    oncancel,
    onretry,
    ondone,
    onconfigure,
  }: ImportTokensResultStepPropsType = $props();

  // ! The step's buttons go up to the dialog's footer. The next step mounts
  // before this one is torn down, so the dialog clears the footer, not the step.
  $effect.pre(() => {
    actions = footer;
  });
</script>

{#if running}
  <span class="text-hint text-muted-foreground tabular-nums" aria-live="polite">
    <RichText
      text={t.import_tokens_importing_progress({
        done: strong(checkedCount),
        total: strong(rows.length),
      })}
    />
  </span>
{:else if cancelled}
  <p class="flex items-center gap-2 text-muted-foreground">
    <Icon name={IconName.X} size={18} />
    <RichText
      text={t.import_tokens_result_cancelled({
        count: importedCount,
        formattedCount: strong(importedCount),
      })}
    />
  </p>
{:else if importedCount > 0}
  <p class={["flex items-center gap-2 text-success-foreground", TINTED_VALUE_CLASSES]}>
    <Icon name={IconName.CHECK} size={18} />
    <RichText
      text={t.import_tokens_result_count({
        count: importedCount,
        formattedCount: strong(importedCount),
      })}
    />
  </p>
{:else}
  <p class="flex items-center gap-2 text-muted-foreground">
    <Icon name={IconName.X} size={18} />
    <RichText
      text={t.import_tokens_result_count({
        count: importedCount,
        formattedCount: strong(importedCount),
      })}
    />
  </p>
{/if}
{#if commitError}
  <p class="text-destructive" role="alert"><RichText text={commitError} /></p>
{/if}
{#if rows.length > 0}
  <ul class="m-0 flex flex-col gap-1.5">
    {#each rows as { line, index, outcome } (index)}
      {@const unsettled =
        outcome.status === ImportTokenOutcomeKind.PENDING ||
        outcome.status === ImportTokenOutcomeKind.CHECKING}
      {@const dead = unsettled && !running}
      {@const status =
        outcome.status === ImportTokenOutcomeKind.IMPORTED
          ? outcome.refreshed
            ? ImportLineStatus.REFRESHED
            : ImportLineStatus.VALID
          : outcome.status === ImportTokenOutcomeKind.FAILED
            ? ImportLineStatus.OTHER_ERROR
            : dead
              ? ImportLineStatus.NOT_IMPORTED
              : ImportLineStatus.CHECKING}
      {@const reason =
        outcome.status === ImportTokenOutcomeKind.FAILED ? describeCode(outcome.problem) : null}
      <ImportTokenLine
        line={{ token: line.token, status, check: line.check, reason }}
        onremove={outcome.status === ImportTokenOutcomeKind.FAILED || dead
          ? () => ondismiss(index)
          : undefined}
      />
    {/each}
  </ul>
{/if}

{#snippet footer()}
  {#if running}
    <TextButton
      label={t.import_tokens_cancel()}
      icon={IconName.X}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={oncancel}
    />
  {:else}
    {#if failedCount > 0}
      <TextButton
        label={t.import_tokens_retry_failed()}
        icon={IconName.REFRESH}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.MD}
        type={ButtonType.BUTTON}
        disabled={committing}
        onclick={onretry}
      />
    {/if}
    {#if configureCount > 0}
      <TextButton
        label={t.common_close()}
        icon={IconName.X}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.MD}
        type={ButtonType.BUTTON}
        disabled={false}
        onclick={ondone}
      />
      <ActionButton
        icon={IconName.CHECK}
        label={t.import_tokens_configure({ count: configureCount })}
        busyLabel={t.common_saving()}
        busy={false}
        disabled={false}
        variant={ButtonVariant.PRIMARY}
        size={ButtonSize.MD}
        type={ButtonType.BUTTON}
        onclick={onconfigure}
      />
    {:else}
      <TextButton
        label={t.common_close()}
        icon={IconName.X}
        variant={ButtonVariant.PRIMARY}
        size={ButtonSize.MD}
        type={ButtonType.BUTTON}
        disabled={false}
        onclick={ondone}
      />
    {/if}
  {/if}
{/snippet}
