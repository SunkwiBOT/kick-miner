<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { retryAuthRead } from "../../lib/state/session";
  import TextButton from "../ui/TextButton.svelte";
  import GateScreen from "./GateScreen.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
</script>

<!-- ! The page loaded but its server does not answer yet: it is read again by itself meanwhile. -->
<GateScreen title={t.offline_title()} text={t.offline_text()} role="status" data-unreachable>
  <TextButton
    label={t.common_retry()}
    icon={IconName.REFRESH}
    variant={ButtonVariant.PRIMARY}
    size={ButtonSize.MD}
    type={ButtonType.BUTTON}
    disabled={false}
    class="w-full"
    onclick={retryAuthRead}
  />
</GateScreen>
