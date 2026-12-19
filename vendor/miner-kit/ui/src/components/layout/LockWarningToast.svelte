<script lang="ts">
  import type { LockWarningToastPropsType } from "../../lib/state/toasts";
  import { mmss } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { ActivityPace, startActivityTimer } from "../../lib/state/activity.svelte";
  import { strong } from "../../lib/text.utils";
  import { SECOND_MS } from "../../lib/time/time.constants";
  import { IconName } from "../../lib/icons.constants";
  import Icon from "../ui/Icon.svelte";
  import IconButton from "../ui/IconButton.svelte";
  import RichText from "../ui/RichText.svelte";
  import { ButtonSize, ButtonVariant } from "../ui/button.constants";

  let { deadline, onclose }: LockWarningToastPropsType = $props();

  let now = $state(performance.now());

  $effect(() =>
    startActivityTimer(
      SECOND_MS,
      () => {
        now = performance.now();
      },
      ActivityPace.REFRESH,
    ),
  );

  const remaining = $derived(Math.max(0, deadline - now));
</script>

<div
  role="status"
  class="relative flex w-toast max-w-[calc(100vw-2rem)] items-start gap-3 rounded-lg border bg-popover p-3 pr-10 text-sm text-popover-foreground shadow-lg"
>
  <Icon name={IconName.CLOCK} size={16} class="mt-0.5 text-muted-foreground" />
  <p class="m-0 flex-1 leading-snug">
    <span aria-hidden="true">
      <RichText text={t.lock_warning_message({ lockTime: strong(mmss(remaining)) })} />
    </span>
    <span class="sr-only">{t.lock_warning_message_a11y()}</span>
  </p>
  <!-- ! One title line tall from the toast's padding: its × is centred on that first line. -->
  <div class="absolute top-3 right-1.5 flex h-[1lh] items-center leading-snug">
    <IconButton
      icon={IconName.X}
      label={t.common_close()}
      busy={false}
      disabled={false}
      variant={ButtonVariant.GHOST}
      size={ButtonSize.SM}
      onclick={onclose}
    />
  </div>
</div>
