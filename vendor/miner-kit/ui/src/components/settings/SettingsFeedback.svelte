<script lang="ts">
  import { Card } from "$lib/components/ui/card";
  import { openLogsDirectory } from "../../lib/api/client";
  import { isTauri } from "../../lib/api/tauri";
  import { describeError } from "../../lib/errors/errors.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { feedbackText } from "../../lib/journal/feedback-text";
  import { IconName } from "../../lib/icons.constants";
  import { app } from "../../lib/state/app.svelte";
  import { PAGE_ICONS, Page, ToastKind } from "../../lib/state/state.constants";
  import { JOURNAL_TAB_PARAM, JournalTab } from "../../lib/state/routes.constants";
  import { navigateTab } from "../../lib/state/router";
  import { toast } from "../../lib/state/toasts";
  import Icon from "../ui/Icon.svelte";
  import RichText from "../ui/RichText.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import LogFilesDialog from "./LogFilesDialog.svelte";

  let listing = $state(false);

  const hint = $derived(feedbackText());

  // ! The desktop app opens the folder itself; a browser lists the server's files to download one.
  const openFolder = async (): Promise<void> => {
    if (!isTauri()) {
      listing = true;

      return;
    }

    try {
      await openLogsDirectory();
    } catch (e: unknown) {
      toast(ToastKind.ERROR, t.action_failed(), { description: describeError(e) });
    }
  };
</script>

<!-- ! The app settings' first line: how to tell a problem or an idea, with the logs. -->
<Card
  class="flex-row flex-wrap items-center gap-3 border-warning-emphasis/40 px-5 py-3.5"
  data-trouble-bar
>
  <Icon name={IconName.HELP} size={18} class="text-warning-emphasis" />
  <span class="flex min-w-60 flex-1 flex-col">
    <strong class="text-sm">{t.settings_section_trouble_title()}</strong>
    <span class="text-hint text-muted-foreground">
      <RichText text={hint.text} links={hint.links} />
    </span>
  </span>
  <TextButton
    label={t.nav_feedback()}
    icon={IconName.ALERT}
    variant={ButtonVariant.PRIMARY}
    size={ButtonSize.MD}
    type={ButtonType.BUTTON}
    disabled={false}
    onclick={() => (app.feedbackDialog = true)}
  />
  <!-- ! The two ways to the logs wrap together, never one left alone on a row. -->
  <span class="flex flex-wrap gap-3">
    <TextButton
      label={t.nav_history()}
      icon={PAGE_ICONS[Page.HISTORY]}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={() => navigateTab(Page.HISTORY, JOURNAL_TAB_PARAM, JournalTab.TECHNICAL)}
    />
    <TextButton
      label={t.common_open_folder()}
      icon={IconName.FOLDER}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={openFolder}
    />
  </span>
</Card>

<LogFilesDialog open={listing} onclose={() => (listing = false)} />
