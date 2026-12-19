<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { retryAuthRead } from "../../lib/state/session";
  import AppLogo from "../ui/AppLogo.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
</script>

<!-- ! The page loaded but its server does not answer yet: it is read again by itself meanwhile. -->
<div class="grid h-full w-full place-items-center bg-background p-6" data-unreachable>
  <div
    class="flex w-full max-w-110 flex-col items-center gap-4 rounded-xl border bg-card p-7 text-center shadow-lg"
    role="status"
  >
    <AppLogo class="size-16" />
    <h1 class="text-xl font-semibold">{t.offline_title()}</h1>
    <p class="text-hint text-muted-foreground">{t.offline_text()}</p>
    <TextButton
      label={t.common_retry()}
      icon={IconName.REFRESH}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={retryAuthRead}
    />
  </div>
</div>
