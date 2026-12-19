<script lang="ts">
  import { reconnectNow } from "../../lib/api/client";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { app } from "../../lib/state/app.svelte";
  import ActionButton from "../ui/ActionButton.svelte";
  import Icon from "../ui/Icon.svelte";
  import RichText from "../ui/RichText.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { NOTICE_TONE_CLASSES, NoticeTone } from "../ui/ui.constants";
  import { CONNECTION_LOST_GRACE_MS } from "./layout.constants";

  let lost = $state(false);
  let busy = $state(false);

  // ! Only once the page shows data it no longer receives, and after a grace: a blip never flashes.
  const frozen = $derived(app.snapshot !== null && !app.connected);

  $effect(() => {
    if (!frozen) {
      lost = false;

      return;
    }

    const timer = setTimeout(() => (lost = true), CONNECTION_LOST_GRACE_MS);

    return () => clearTimeout(timer);
  });

  const retry = async (): Promise<void> => {
    busy = true;
    await reconnectNow();
    busy = false;
  };
</script>

<!-- ! The live region stays in the page so its line is announced when it appears. -->
<div role="status">
  {#if lost}
    <div
      class={[
        "flex flex-wrap items-center gap-x-3 gap-y-1.5 border-b px-6 py-1.5 max-md:px-3",
        NOTICE_TONE_CLASSES[NoticeTone.DANGER],
      ]}
      data-connection-banner
    >
      <Icon name={IconName.CLOUD_OFF} size={16} />
      <span class="min-w-0 flex-1 text-sm"><RichText text={t.connection_lost()} /></span>
      <ActionButton
        icon={IconName.REFRESH}
        label={t.common_retry()}
        busyLabel={t.connection_reconnecting()}
        {busy}
        disabled={false}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.SM}
        type={ButtonType.BUTTON}
        onclick={retry}
      />
    </div>
  {/if}
</div>
