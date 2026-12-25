<script lang="ts">
  import type { PauseScope } from "../../lib/accounts/account-state.constants";
  import { RESUME_LABELS } from "../../lib/accounts/accounts.utils";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { resumeAccounts } from "../../lib/state/pause";
  import ActionButton from "./ActionButton.svelte";
  import { ButtonType, type ButtonSize, type ButtonVariant } from "./button.constants";

  type ResumeButtonPropsType = {
    accounts: AccountSnapshotType[];
    scope: PauseScope;
    variant: ButtonVariant;
    size: ButtonSize;
    disabled?: boolean;
  };

  let { accounts, scope, variant, size, disabled = false }: ResumeButtonPropsType = $props();

  let busy = $state(false);

  const resume = async (): Promise<void> => {
    busy = true;
    await resumeAccounts(scope, accounts, Date.now());
    busy = false;
  };
</script>

<ActionButton
  icon={IconName.PLAY}
  label={RESUME_LABELS[scope]()}
  busyLabel={t.action_resuming()}
  {busy}
  {disabled}
  {variant}
  {size}
  type={ButtonType.BUTTON}
  onclick={resume}
/>
