<script lang="ts">
  import type { Snippet } from "svelte";

  import {
    ImportLineStatus,
    ImportStep,
    type SentLineType,
    type TokenLineType,
  } from "../../lib/accounts/token-import.utils";
  import { sendCommand, startImportTokens } from "../../lib/api/client";
  import type { AccountSettingsPatchType } from "../../lib/bindings/AccountSettingsPatchType";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { CommandName } from "../../lib/bindings/CommandName";
  import { ImportTokenOutcomeKind } from "../../lib/bindings/ImportTokenOutcomeKind";
  import type { ImportTokenOutcomeType } from "../../lib/bindings/ImportTokenOutcomeType";
  import { ImportTokensFlowStatus } from "../../lib/bindings/ImportTokensFlowStatus";
  import type { TokenCheckType } from "../../lib/bindings/TokenCheckType";
  import { describeError } from "../../lib/errors/errors.utils";
  import { account as accountOf, app } from "../../lib/state/app.svelte";
  import { refresh, reportFailure } from "../../lib/state/session";
  import { stepTop } from "../ui/step-top.svelte";
  import ImportTokensListStep from "./ImportTokensListStep.svelte";
  import ImportTokensResultStep from "./ImportTokensResultStep.svelte";
  import ImportTokensSettingsStep from "./ImportTokensSettingsStep.svelte";
  import SetupWizard from "./SetupWizard.svelte";
  import SignInResult from "./SignInResult.svelte";

  type ImportTokensDialogPropsType = {
    onclose: () => void;
    // ! A platform with a sign-in code offers it from the empty paste field.
    onusecode?: () => void;
    finishing: boolean;
    actions: Snippet | undefined;
    flowId: string | null;
    wizardOpen: boolean;
    // ! The first step with nothing pasted yet: a dialog may show its other ways in beside it.
    pasting?: boolean;
    // ! Something pasted or a step passed: closing then asks to discard.
    dirty: boolean;
    // ! Sending the tokens, or their import running: the dialog's cross cancels it.
    busy: boolean;
  };

  let {
    onclose,
    onusecode,
    finishing = $bindable(),
    actions = $bindable(),
    flowId = $bindable(null),
    wizardOpen = $bindable(false),
    pasting = $bindable(true),
    dirty = $bindable(false),
    busy = $bindable(false),
  }: ImportTokensDialogPropsType = $props();

  const PENDING_OUTCOME: ImportTokenOutcomeType = { status: ImportTokenOutcomeKind.PENDING };

  // ! The vault-locked branch in `LoginDialog` renders in place of this
  // component until `app.snapshot` exists, so this throws only if that
  // invariant is ever broken, never in normal use.
  const requireDefaultPatch = (): AccountSettingsPatchType => {
    if (!app.snapshot) {
      throw new Error("ImportTokensDialog mounted before app.snapshot exists");
    }

    return app.snapshot.import_default_patch;
  };

  // ! Each step puts its buttons in the dialog's footer through `actions`, the wizard step too.
  let step = $state<ImportStep>(ImportStep.LIST);

  $effect.pre(() => {
    return () => {
      actions = undefined;
    };
  });

  $effect(() => {
    wizardOpen = step === ImportStep.WIZARD;
  });

  let lines = $state<TokenLineType[]>([]);

  $effect(() => {
    pasting = step === ImportStep.LIST && lines.length === 0;
  });

  // ! Defaults from the backend's own `AccountSettings::default()`, see
  // `AccountSettingsPatch::defaults()`. `$state.snapshot` takes the deep
  // plain copy: `structuredClone` chokes on the reactive proxy itself.
  let patch = $state<AccountSettingsPatchType>($state.snapshot(requireDefaultPatch()));
  let overwriteExisting = $state(false);
  let committing = $state(false);
  let commitError = $state<string | null>(null);

  let sentLines = $state<SentLineType[]>([]);
  let dismissed = $state<ReadonlySet<number>>(new Set());
  // ! An index is frozen exactly once: writing the same outcome back to
  // `sentLines` on every effect run (a fresh object each poll, never equal
  // by reference) reschedules this effect forever and trips Svelte's own
  // update-depth guard.
  let frozen = $state<ReadonlySet<number>>(new Set());

  const importableLines = $derived(
    lines.filter(
      (line) =>
        line.status === ImportLineStatus.VALID || line.status === ImportLineStatus.ALREADY_ADDED,
    ),
  );

  const alreadyAddedCount = $derived(
    lines.filter((line) => line.status === ImportLineStatus.ALREADY_ADDED).length,
  );

  const importFlow = $derived(
    app.snapshot?.import && app.snapshot.import.flow_id === flowId ? app.snapshot.import : null,
  );

  const importRunning = $derived(importFlow?.status === ImportTokensFlowStatus.RUNNING);
  const importCancelled = $derived(importFlow?.status === ImportTokensFlowStatus.CANCELLED);

  let wizardDirty = $state(false);

  $effect(() => {
    dirty = step !== ImportStep.LIST || lines.length > 0 || wizardDirty;
    busy = committing || importRunning;
  });

  $effect(() => () => {
    dirty = false;
    busy = false;
  });

  // ! A frozen outcome (once past `PENDING`/`CHECKING`) belongs to the
  // line itself from then on: a retry re-points `flowId`/`flowIndex` at
  // the new flow and clears the freeze, so the same row picks up the new
  // flow's outcome instead of a copy being appended for it.
  const outcomeOf = (line: SentLineType): ImportTokenOutcomeType => {
    if (importFlow && line.flowId === importFlow.flow_id) {
      return importFlow.lines[line.flowIndex] ?? line.outcome;
    }

    return line.outcome;
  };

  const resultRows = $derived(
    sentLines
      .map((line, index) => ({ line, index, outcome: outcomeOf(line) }))
      .filter(({ index }) => !dismissed.has(index)),
  );

  const resultCheckedCount = $derived(
    resultRows.filter(
      ({ outcome }) =>
        outcome.status !== ImportTokenOutcomeKind.PENDING &&
        outcome.status !== ImportTokenOutcomeKind.CHECKING,
    ).length,
  );

  const importedCount = $derived(
    resultRows.filter(({ outcome }) => outcome.status === ImportTokenOutcomeKind.IMPORTED).length,
  );

  // ! Every account this batch actually touched: a brand-new one always,
  // one already listed (its sign-in refreshed, as the core tells) only if
  // the user asked to overwrite its stored settings too: same scope the
  // "overwrite existing settings" choice already controls at commit time,
  // carried over to who the setup wizard configures once the import is done.
  const wizardFresh = $derived(
    resultRows.every(
      ({ outcome }) => outcome.status !== ImportTokenOutcomeKind.IMPORTED || !outcome.refreshed,
    ),
  );
  const wizardAccounts = $derived(
    resultRows
      .filter(
        ({ outcome }) =>
          outcome.status === ImportTokenOutcomeKind.IMPORTED &&
          (!outcome.refreshed || overwriteExisting),
      )
      .map(({ outcome }) =>
        outcome.status === ImportTokenOutcomeKind.IMPORTED ? accountOf(outcome.account_id) : null,
      )
      .filter((a): a is AccountSnapshotType => a !== null),
  );

  const signedIn = $derived.by(() => {
    const only =
      sentLines.length === 1 && resultRows.length === 1 && !importRunning
        ? resultRows[0].outcome
        : null;

    if (only?.status !== ImportTokenOutcomeKind.IMPORTED) {
      return null;
    }

    const signedInAccount = accountOf(only.account_id);

    return signedInAccount ? { account: signedInAccount, refreshed: only.refreshed } : null;
  });

  // ! Cancelling a running import leaves the lines it never settled as
  // `PENDING`/`CHECKING` forever (the backend has nothing to flip them
  // to): once the flow stops running, those are dead ends too, exactly
  // like a `FAILED` line: retryable and dismissible the same way.
  const failedRows = $derived(
    resultRows.filter(
      ({ outcome }) =>
        outcome.status === ImportTokenOutcomeKind.FAILED ||
        (!importRunning &&
          (outcome.status === ImportTokenOutcomeKind.PENDING ||
            outcome.status === ImportTokenOutcomeKind.CHECKING)),
    ),
  );

  const dismissFailed = (index: number): void => {
    dismissed = new Set([...dismissed, index]);
  };

  // ! Freezes each line's outcome onto `sentLines` once its own flow
  // settles it (and drops the raw token once imported): a row keeps this
  // frozen outcome past its flow being replaced by a retry's, until that
  // retry re-points it at the new flow and clears the freeze itself.
  $effect(() => {
    const flow = importFlow;

    if (!flow) {
      return;
    }

    sentLines.forEach((line, index) => {
      const outcome = flow.lines[line.flowIndex];

      if (
        line.flowId !== flow.flow_id ||
        !outcome ||
        frozen.has(index) ||
        (flow.status !== ImportTokensFlowStatus.CANCELLED &&
          (outcome.status === ImportTokenOutcomeKind.PENDING ||
            outcome.status === ImportTokenOutcomeKind.CHECKING))
      ) {
        return;
      }

      sentLines[index] = {
        ...line,
        outcome,
        token: outcome.status === ImportTokenOutcomeKind.IMPORTED ? "" : line.token,
      };
      frozen = new Set([...frozen, index]);
    });
  });

  const start = async (
    tokens: { token: string; check: TokenCheckType | null }[],
    retryIndexes: number[] | null,
  ): Promise<void> => {
    committing = true;
    finishing = true;
    commitError = null;

    try {
      const started = await startImportTokens(
        tokens.map((line) => line.token),
        $state.snapshot(patch),
        overwriteExisting,
      );

      if (retryIndexes) {
        retryIndexes.forEach((sentIndex, flowIndex) => {
          sentLines[sentIndex] = {
            ...sentLines[sentIndex],
            outcome: PENDING_OUTCOME,
            flowId: started.flow_id,
            flowIndex,
          };
        });
        frozen = new Set([...frozen].filter((index) => !retryIndexes.includes(index)));
      } else {
        sentLines = [
          ...sentLines,
          ...tokens.map((line, flowIndex) => ({
            ...line,
            outcome: PENDING_OUTCOME,
            flowId: started.flow_id,
            flowIndex,
          })),
        ];
      }

      flowId = started.flow_id;
      lines = [];
      await refresh();
      step = ImportStep.RESULT;
    } catch (e: unknown) {
      commitError = describeError(e);
    } finally {
      committing = false;
      finishing = false;
    }
  };

  const commit = (): Promise<void> =>
    start(
      importableLines.map((line) => ({ token: line.token, check: line.check })),
      null,
    );

  const retryFailed = (): Promise<void> =>
    start(
      failedRows.map(({ line }) => ({ token: line.token, check: line.check })),
      failedRows.map(({ index }) => index),
    );

  const cancelImport = async (): Promise<void> => {
    try {
      await sendCommand({ command: CommandName.CANCEL_IMPORT_TOKENS });
    } catch (e: unknown) {
      reportFailure(e);
    }
  };

  // ! The dialog closing outright goes through `onclose`/`LoginDialog`'s
  // own cancel-or-dismiss; switching to the sign-in-code step instead
  // unmounts this component without going through `onclose`, so it
  // cancels a running import itself before handing off.
  const useCode = (handOff: () => void): void => {
    if (importRunning) {
      void cancelImport();
    }

    handOff();
  };
</script>

<div class="contents" {@attach stepTop(() => step)}>
  {#if step === ImportStep.LIST}
    <ImportTokensListStep
      bind:lines
      bind:actions
      onnext={() => (step = ImportStep.SETTINGS)}
      onusecode={onusecode && (() => useCode(onusecode))}
    />
  {:else if step === ImportStep.SETTINGS}
    <ImportTokensSettingsStep
      importable={importableLines}
      {alreadyAddedCount}
      bind:patch
      bind:overwriteExisting
      {committing}
      {commitError}
      bind:actions
      onback={() => (step = ImportStep.LIST)}
      oncommit={commit}
    />
  {:else if step === ImportStep.RESULT && signedIn}
    <SignInResult
      account={signedIn.account}
      refreshed={signedIn.refreshed}
      bind:actions
      {onclose}
      onconfigure={wizardAccounts.length > 0 ? () => (step = ImportStep.WIZARD) : undefined}
    />
  {:else if step === ImportStep.RESULT}
    <ImportTokensResultStep
      rows={resultRows}
      running={importRunning}
      cancelled={importCancelled}
      {importedCount}
      checkedCount={resultCheckedCount}
      failedCount={failedRows.length}
      configureCount={wizardAccounts.length}
      {committing}
      {commitError}
      bind:actions
      ondismiss={dismissFailed}
      oncancel={() => void cancelImport()}
      onretry={() => void retryFailed()}
      ondone={onclose}
      onconfigure={() => (step = ImportStep.WIZARD)}
    />
  {:else if step === ImportStep.WIZARD}
    <SetupWizard
      accounts={wizardAccounts}
      fresh={wizardFresh}
      {onclose}
      bind:finishing
      bind:dirty={wizardDirty}
      bind:actions
    />
  {/if}
</div>
