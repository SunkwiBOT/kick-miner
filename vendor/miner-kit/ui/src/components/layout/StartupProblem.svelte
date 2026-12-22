<script lang="ts">
  import { cn } from "$lib/utils";
  import { openDataDirectory, quitApp } from "../../lib/api/client";
  import { ErrorApiMessage } from "../../lib/bindings/ErrorApiMessage";
  import type { StartupProblemType } from "../../lib/bindings/StartupProblemType";
  import { describeCode, describeError } from "../../lib/errors/errors.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { ToastKind } from "../../lib/state/state.constants";
  import { toast } from "../../lib/state/toasts";
  import { RELEASES_URL } from "../../lib/partners.constants";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import Badge from "../ui/Badge.svelte";
  import ExternalButton from "../ui/ExternalButton.svelte";
  import FolderField from "../ui/FolderField.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import GateScreen from "./GateScreen.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { NOTICE_TONE_CLASSES, NoticeTone } from "../ui/ui.constants";
  import { IconName } from "../../lib/icons.constants";

  type StartupProblemPropsType = { problem: StartupProblemType };

  let { problem }: StartupProblemPropsType = $props();

  const newerData = $derived(problem.code === ErrorApiMessage.NEWER_DATA);

  const act = async (action: () => Promise<void>): Promise<void> => {
    try {
      await action();
    } catch (e: unknown) {
      toast(ToastKind.ERROR, t.action_failed(), { description: describeError(e) });
    }
  };
</script>

<GateScreen
  title={t.startup_title()}
  text={newerData ? describeCode(problem.code) : t.startup_text()}
>
  {#snippet badge()}<Badge text={`v${problem.version}`} meaning={BadgeMeaning.LABEL} />{/snippet}
  <div class="flex flex-col gap-4 text-left">
    {#if newerData}
      <ExternalButton
        url={RELEASES_URL}
        label={t.startup_see_versions()}
        variant={ButtonVariant.PRIMARY}
        size={ButtonSize.MD}
        icon={IconName.IMPORT}
        class="self-center"
      />
    {/if}
    <p
      class={cn(
        "rounded-lg border px-3 py-2 font-mono text-xs break-words",
        NOTICE_TONE_CLASSES[NoticeTone.DANGER],
      )}
    >
      {problem.detail}
    </p>
    <FolderField
      id="startup-data-dir"
      label={t.settings_data_folder()}
      path={problem.data_dir}
      open={openDataDirectory}
    />
    <div class="flex flex-wrap justify-end gap-2">
      <TextButton
        label={t.startup_quit()}
        icon={IconName.X}
        variant={newerData ? ButtonVariant.OUTLINE : ButtonVariant.PRIMARY}
        size={ButtonSize.MD}
        type={ButtonType.BUTTON}
        disabled={false}
        onclick={() => act(quitApp)}
      />
    </div>
  </div>
</GateScreen>
