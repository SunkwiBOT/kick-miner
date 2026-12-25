<script lang="ts">
  import type { Snippet } from "svelte";

  import {
    buildTokenLines,
    dedupeByAccount,
    ImportLineStatus,
    parseTokenLines,
    type TokenLineType,
  } from "../../lib/accounts/token-import.utils";
  import { checkPastedToken } from "../../lib/api/client";
  import { ErrorApiMessage } from "../../lib/bindings/ErrorApiMessage";
  import type { TokenCheckType } from "../../lib/bindings/TokenCheckType";
  import { describeError, toApiError } from "../../lib/errors/errors.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { coreLimits } from "../../lib/state/limits";
  import { strong } from "../../lib/text.utils";
  import { PLATFORM_TOKEN_PASTE_HELP, TOKEN_PASTE_INTRO } from "../../platform/tokens";
  import { cn } from "$lib/utils";
  import { Textarea } from "$lib/components/ui/textarea";
  import ActionButton from "../ui/ActionButton.svelte";
  import Icon from "../ui/Icon.svelte";
  import RichText from "../ui/RichText.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { WINDOW_LIST_CLASSES } from "../ui/ui.constants";
  import ImportTokenLine from "./ImportTokenLine.svelte";
  import { edgeFade } from "../ui/edge-fade.utils";

  type ImportTokensListStepPropsType = {
    lines: TokenLineType[];
    actions: Snippet | undefined;
    onnext: () => void;
    // ! Leaves the paste field for the sign-in code, on a platform that has one.
    onusecode: (() => void) | undefined;
  };

  let {
    lines = $bindable(),
    actions = $bindable(),
    onnext,
    onusecode,
  }: ImportTokensListStepPropsType = $props();

  let pasted = $state("");
  let pasteError = $state<string | null>(null);
  let pasteShown = $state(false);
  let checking = $state(false);
  let cancelRequested = false;
  let inflight: AbortController | null = null;

  const pendingCount = $derived(
    lines.filter((line) => line.status === ImportLineStatus.PENDING).length,
  );

  const checkedCount = $derived(
    lines.filter(
      (line) =>
        line.status !== ImportLineStatus.PENDING && line.status !== ImportLineStatus.CHECKING,
    ).length,
  );

  const importableCount = $derived(
    lines.filter(
      (line) =>
        line.status === ImportLineStatus.VALID || line.status === ImportLineStatus.ALREADY_ADDED,
    ).length,
  );

  const checkAgainCount = $derived(
    lines.filter((line) => line.status === ImportLineStatus.OTHER_ERROR).length,
  );

  const canAdvance = $derived(
    lines.length === 0 ? pasted.trim() !== "" : pendingCount > 0 || importableCount > 0,
  );

  const settleCheck = (
    index: number,
    check: TokenCheckType | null,
    status: ImportLineStatus,
    reason: string | null,
  ): void => {
    lines[index] = { ...lines[index], status, check, reason };
    lines = dedupeByAccount(lines);
  };

  const runChecks = async (indexes: number[]): Promise<void> => {
    checking = true;
    cancelRequested = false;

    try {
      for (const index of indexes) {
        if (cancelRequested) {
          break;
        }

        lines[index] = { ...lines[index], status: ImportLineStatus.CHECKING };
        inflight = new AbortController();

        try {
          const check = await checkPastedToken(lines[index].token, inflight.signal);

          settleCheck(
            index,
            check,
            check.already_added ? ImportLineStatus.ALREADY_ADDED : ImportLineStatus.VALID,
            null,
          );
        } catch (e: unknown) {
          // ! `cancelChecking` aborts the in-flight request: that is not a
          // network problem, the line just never got its answer and goes
          // back to pending so it can be checked again like any other.
          if (cancelRequested) {
            lines[index] = { ...lines[index], status: ImportLineStatus.PENDING };

            continue;
          }

          const code = toApiError(e).code;
          const status =
            code === ErrorApiMessage.INVALID_TOKEN
              ? ImportLineStatus.INVALID
              : ImportLineStatus.OTHER_ERROR;

          settleCheck(
            index,
            null,
            status,
            status === ImportLineStatus.OTHER_ERROR ? describeError(e) : null,
          );
        } finally {
          inflight = null;
        }
      }
    } finally {
      checking = false;
    }
  };

  const pendingIndexes = (): number[] =>
    lines.flatMap((line, index) => (line.status === ImportLineStatus.PENDING ? [index] : []));

  const advance = async (): Promise<void> => {
    if (lines.length === 0) {
      const tokens = parseTokenLines(pasted);

      if (tokens.length === 0) {
        return;
      }

      const { token_import_max: importMax, token_line_max_chars: lineMaxChars } = coreLimits();

      if (tokens.length > importMax) {
        pasteError = t.import_tokens_too_many({ maxTokens: strong(importMax) });

        return;
      }

      if (tokens.some((token) => token.length > lineMaxChars)) {
        pasteError = t.import_tokens_line_too_long({ maxLineLength: strong(lineMaxChars) });

        return;
      }

      pasteError = null;
      pasted = "";
      lines = buildTokenLines(tokens).map((line) => ({ ...line, check: null, reason: null }));
      await runChecks(pendingIndexes());

      return;
    }

    if (pendingCount > 0) {
      await runChecks(pendingIndexes());

      return;
    }

    onnext();
  };

  const cancelChecking = (): void => {
    cancelRequested = true;
    inflight?.abort();
  };

  // ! Checked lines are never dropped on the way back: the paste field
  // gets its tokens back instead of leaving token mode outright.
  const backToPaste = (): void => {
    pasted = lines.map((line) => line.token).join("\n");
    lines = [];
  };

  const checkAgain = async (): Promise<void> => {
    const indexes = lines.flatMap((line, index) =>
      line.status === ImportLineStatus.OTHER_ERROR ? [index] : [],
    );

    for (const index of indexes) {
      lines[index] = { ...lines[index], status: ImportLineStatus.PENDING, reason: null };
    }

    await runChecks(indexes);
  };

  // ! The step's buttons go up to the dialog's footer. The next step mounts
  // before this one is torn down, so the dialog clears the footer, not the step.
  $effect.pre(() => {
    actions = footer;
  });

  // ! Stops the validation loop and drops whatever check is in flight on unmount.
  $effect(() => {
    return () => {
      cancelRequested = true;
      inflight?.abort();
    };
  });
</script>

{#if lines.length === 0}
  <div class="flex flex-col gap-4">
    <div class="flex flex-col gap-2">
      {#if TOKEN_PASTE_INTRO}<p class="text-hint text-muted-foreground">
          <RichText text={TOKEN_PASTE_INTRO()} />
        </p>{/if}
      <div class="relative">
        <Textarea
          id="import-tokens-paste"
          rows={6}
          placeholder={t.import_tokens_placeholder()}
          aria-label={t.login_tokens_label()}
          spellcheck={false}
          autocomplete="off"
          autocapitalize="off"
          autocorrect="off"
          class={cn("pr-9", !pasteShown && pasted !== "" && "[font-family:text-security-disc]")}
          bind:value={pasted}
          oninput={() => (pasteError = null)}
        />
        <button
          type="button"
          class="absolute top-1.5 right-1.5 flex size-7 items-center justify-center rounded-md text-muted-foreground hover:bg-muted hover:text-foreground"
          aria-controls="import-tokens-paste"
          aria-pressed={pasteShown}
          aria-label={pasteShown ? t.secret_hide() : t.secret_show()}
          onclick={() => (pasteShown = !pasteShown)}
        >
          <Icon name={pasteShown ? IconName.EYE_OFF : IconName.EYE} size={15} />
        </button>
      </div>
      <p class="text-hint text-muted-foreground">{t.login_tokens_hint()}</p>
      {#if pasteError}
        <p class="text-destructive" role="alert"><RichText text={pasteError} /></p>
      {/if}
    </div>
    {#each PLATFORM_TOKEN_PASTE_HELP as PasteHelp, index (index)}<PasteHelp />{/each}
  </div>
{:else}
  <ul
    class={cn(
      "m-0 flex flex-col gap-1.5 overflow-y-auto rounded-lg border border-input bg-input/30 p-2",
      WINDOW_LIST_CLASSES,
    )}
    {@attach edgeFade}
    aria-label={t.import_tokens_title()}
    aria-busy={checking}
  >
    {#each lines as line, index (index)}
      <ImportTokenLine {line} onremove={undefined} />
    {/each}
  </ul>
  <span class="text-hint text-muted-foreground tabular-nums" aria-live="polite">
    <RichText
      text={t.import_progress({ done: strong(checkedCount), total: strong(lines.length) })}
    />
  </span>
{/if}

{#snippet footer()}
  {#if checking}
    <TextButton
      label={t.common_cancel()}
      icon={IconName.X}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={cancelChecking}
    />
  {:else if lines.length > 0 || onusecode}
    <TextButton
      label={t.common_back()}
      icon={IconName.ARROW_LEFT}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={lines.length > 0 || !onusecode ? backToPaste : onusecode}
    />
  {/if}
  {#if !checking && checkAgainCount > 0}
    <TextButton
      label={t.import_check_again({ entryCount: strong(checkAgainCount) })}
      icon={IconName.REFRESH}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={() => void checkAgain()}
    />
  {/if}
  <ActionButton
    icon={IconName.CHECK}
    label={t.common_next()}
    busyLabel={t.login_tokens_checking()}
    busy={checking}
    disabled={!canAdvance}
    variant={ButtonVariant.PRIMARY}
    size={ButtonSize.MD}
    type={ButtonType.BUTTON}
    onclick={advance}
  />
{/snippet}
