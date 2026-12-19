<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { app } from "../../lib/state/app.svelte";
  import { strong } from "../../lib/text.utils";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import { ChangeSection } from "../../lib/whats-new/whats-new.constants";
  import { showWhatsNew, whatsNew } from "../../lib/whats-new/whats-new.svelte";
  import { APP_TITLE, REPO_URL } from "../../platform/platform.constants";
  import { welcomeDone } from "../../platform/welcome";
  import AppLogo from "../ui/AppLogo.svelte";
  import Badge from "../ui/Badge.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import ExternalButton from "../ui/ExternalButton.svelte";
  import Markdown from "../ui/Markdown.svelte";
  import RichText from "../ui/RichText.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";

  const SECTION_TITLES: Record<ChangeSection, () => string> = {
    [ChangeSection.FEATURES]: () => t.whats_new_features(),
    [ChangeSection.FIXES]: () => t.whats_new_fixes(),
    [ChangeSection.CHANGES]: () => t.whats_new_changes(),
  };

  // ! Never over another window (sign-in, setup): it waits for the next free moment.
  $effect(() => {
    const snapshot = app.snapshot;
    const since = snapshot?.whats_new_since;

    if (
      snapshot &&
      since &&
      welcomeDone(snapshot) &&
      !app.loginDialog &&
      !app.accountDialog &&
      !app.feedbackDialog
    ) {
      void showWhatsNew(since, snapshot.version);
    }
  });

  const close = (): void => {
    whatsNew.open = false;
  };
</script>

<Dialog
  open={whatsNew.open}
  title={t.whats_new_title()}
  wide={false}
  dismissible={true}
  dirty={false}
  busy={false}
  closeLabel={t.common_close()}
  onclose={close}
>
  {#snippet lead()}<AppLogo class="size-7 shrink-0" />{/snippet}

  <p class="text-sm text-muted-foreground">
    <RichText
      text={t.whats_new_text({
        appName: APP_TITLE,
        version: strong(whatsNew.version),
        previous: strong(whatsNew.since),
      })}
    />
  </p>

  {#if whatsNew.releases.length === 0}
    <p class="rounded-lg border bg-muted/30 px-3 py-2 text-hint text-muted-foreground">
      {t.whats_new_empty()}
    </p>
  {:else}
    <ol class="flex flex-col" data-whats-new-releases>
      {#each whatsNew.releases as release (release.version)}
        <li class="flex flex-col gap-2 border-t pt-4 not-first:mt-4 first:border-t-0 first:pt-0">
          <h3 class="self-start">
            <Badge
              text={`v${release.version}`}
              meaning={release.version === whatsNew.version
                ? BadgeMeaning.ACTIVE
                : BadgeMeaning.LABEL}
            />
          </h3>
          {#each release.changes as change (change.section)}
            <section class="flex flex-col gap-1">
              <h4 class="text-hint font-semibold text-foreground">
                {SECTION_TITLES[change.section]()}
              </h4>
              <Markdown markdown={change.markdown} />
            </section>
          {/each}
        </li>
      {/each}
    </ol>
  {/if}

  {#snippet footer()}
    <TextButton
      label={t.common_close()}
      icon={IconName.X}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={close}
    />
    <ExternalButton
      url={REPO_URL}
      label={t.whats_new_star()}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      icon={IconName.STAR}
      onfollow={close}
    />
  {/snippet}
</Dialog>
