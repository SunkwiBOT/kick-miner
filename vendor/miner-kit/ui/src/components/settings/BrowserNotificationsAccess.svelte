<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import {
    allowBrowserNotifications,
    browserNotifications,
  } from "../../lib/notifications/browser-notifications.svelte";
  import {
    BrowserNotificationBlock,
    BrowserPermission,
  } from "../../lib/notifications/browser-notifications.constants";
  import { strong } from "../../lib/text.utils";
  import Notice from "../ui/Notice.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { NoticeTone } from "../ui/ui.constants";

  const reasonId = $props.id();
  const blocked = $derived(
    browserNotifications.block !== null ||
      browserNotifications.permission === BrowserPermission.DENIED,
  );
</script>

<!-- ! Under a switch that is on: what this browser still needs before it shows anything. -->
<div
  class="flex flex-col items-start gap-2 pb-3"
  data-browser-notifications={browserNotifications.block ?? browserNotifications.permission}
>
  {#if browserNotifications.block === null && browserNotifications.permission === BrowserPermission.GRANTED}
    <p class="text-hint text-muted-foreground">{t.settings_browser_notifications_allowed()}</p>
  {:else}
    <TextButton
      label={t.settings_browser_notifications_allow()}
      icon={IconName.BELL}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.SM}
      type={ButtonType.BUTTON}
      disabled={blocked}
      describedby={blocked ? reasonId : undefined}
      onclick={() => void allowBrowserNotifications()}
    />
    {#if blocked}
      <div id={reasonId} class="w-full">
        {#if browserNotifications.block === BrowserNotificationBlock.INSECURE}
          <Notice
            tone={NoticeTone.WARNING}
            text={t.settings_browser_notifications_insecure({ address: strong(location.host) })}
          />
        {:else if browserNotifications.block === BrowserNotificationBlock.UNSUPPORTED}
          <p class="text-hint text-muted-foreground">
            {t.settings_browser_notifications_unsupported()}
          </p>
        {:else}
          <Notice tone={NoticeTone.WARNING} text={t.settings_browser_notifications_denied()} />
        {/if}
      </div>
    {/if}
  {/if}
</div>
