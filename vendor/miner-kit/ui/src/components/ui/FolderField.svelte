<script lang="ts">
  import { Input } from "$lib/components/ui/input";
  import { describeError } from "../../lib/errors/errors.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { ToastKind } from "../../lib/state/state.constants";
  import { toast } from "../../lib/state/toasts";
  import FieldActions from "./FieldActions.svelte";
  import FormField from "./FormField.svelte";
  import TextButton from "./TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "./button.constants";

  // ! `open` only where the app can open a folder on this machine: the desktop app, never a
  // browser looking at a server's folder.
  type FolderFieldPropsType = {
    id: string;
    label: string;
    hint?: string;
    path: string;
    open?: () => Promise<void>;
  };

  let { id, label, hint, path, open }: FolderFieldPropsType = $props();

  const openFolder = async (action: () => Promise<void>): Promise<void> => {
    try {
      await action();
    } catch (e: unknown) {
      toast(ToastKind.ERROR, t.action_failed(), { description: describeError(e) });
    }
  };
</script>

{#snippet field()}
  <Input {id} class="font-mono" value={path} readonly={true} />
{/snippet}

<FormField {id} {label} {hint}>
  {#if open}
    {#snippet actions()}
      <TextButton
        label={t.common_open_folder()}
        icon={IconName.FOLDER}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.MD}
        type={ButtonType.BUTTON}
        disabled={false}
        onclick={() => openFolder(open)}
      />
    {/snippet}
    <FieldActions {field} {actions} />
  {:else}
    {@render field()}
  {/if}
</FormField>
