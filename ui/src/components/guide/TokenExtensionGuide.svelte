<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { ACCOUNT_TOKEN_NAME } from "../../lib/browsers/account-token.constants";
  import { TOKEN_EXTENSION_GUIDE_STEPS } from "../../lib/guide/token-extension-guide.constants";
  import StepGuide from "./StepGuide.svelte";
  import TokenExtensionGuideStage from "./TokenExtensionGuideStage.svelte";
</script>

<StepGuide
  toggle={t.login_extension_guide_toggle()}
  steps={TOKEN_EXTENSION_GUIDE_STEPS}
  note={t.login_extension_guide_note({ name: ACCOUNT_TOKEN_NAME })}
>
  {#snippet stage(frame)}<TokenExtensionGuideStage {...frame} />{/snippet}
</StepGuide>
