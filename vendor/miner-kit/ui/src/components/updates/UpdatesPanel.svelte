<script lang="ts">
  import type { Snippet } from "svelte";

  import { t } from "../../lib/i18n/i18n.svelte";
  import { ticker } from "../../lib/state/ticker.svelte";
  import { strong } from "../../lib/text.utils";
  import { relativeTime } from "../../lib/time/time.utils";
  import { UpdateCheck, UpdateStage } from "../../lib/updates/updates.constants";
  import {
    askInstall,
    availableVersion,
    checkUpdates,
    installStatus,
    updates,
    updatesInApp,
  } from "../../lib/updates/updates.svelte";
  import ActionButton from "../ui/ActionButton.svelte";
  import RichText from "../ui/RichText.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { TINTED_VALUE_CLASSES } from "../ui/ui.constants";
  import { IconName } from "../../lib/icons.constants";
  import ReleaseNotes from "./ReleaseNotes.svelte";
  import ServerUpdateSteps from "./ServerUpdateSteps.svelte";

  type UpdatesPanelPropsType = { checkedAt: string | null; actions: Snippet };

  let { checkedAt, actions }: UpdatesPanelPropsType = $props();

  const version = $derived(availableVersion());
  const current = $derived(!version && updates.check === UpdateCheck.CURRENT);

  const status = $derived.by((): string => {
    if (version) {
      return installStatus(version) ?? t.updates_available({ version: strong(version) });
    }

    return current ? t.updates_current() : "";
  });

  const lastChecked = $derived(
    checkedAt
      ? t.updates_last_checked({ checkedTime: strong(relativeTime(checkedAt, ticker.now)) })
      : t.updates_never_checked(),
  );
</script>

<div class="flex flex-col gap-1">
  <div aria-live="polite" class="flex flex-col gap-1 empty:hidden">
    {#if status}
      <p class={["text-hint", current && ["text-success-foreground", TINTED_VALUE_CLASSES]]}>
        <RichText text={status} />
      </p>
    {/if}
    {#if updates.check === UpdateCheck.FAILED}
      <p class="text-hint text-destructive" role="alert">{t.updates_check_failed()}</p>
    {/if}
  </div>
  <p class="text-hint text-muted-foreground"><RichText text={lastChecked} /></p>
</div>
<ReleaseNotes />
{#if !updatesInApp() && version}
  <ServerUpdateSteps />
{/if}
<div class="flex flex-wrap gap-2">
  <ActionButton
    icon={IconName.REFRESH}
    label={t.updates_check_now()}
    busyLabel={t.updates_checking()}
    busy={updates.check === UpdateCheck.CHECKING}
    disabled={updates.stage !== UpdateStage.IDLE}
    variant={ButtonVariant.DEFAULT}
    size={ButtonSize.MD}
    type={ButtonType.BUTTON}
    onclick={checkUpdates}
  />
  {#if updatesInApp() && version}
    <ActionButton
      icon={IconName.IMPORT}
      label={t.updates_install()}
      busyLabel={t.updates_installing()}
      busy={updates.stage !== UpdateStage.IDLE}
      disabled={false}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      onclick={askInstall}
    />
  {/if}
  {@render actions()}
</div>
