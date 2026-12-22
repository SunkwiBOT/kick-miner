<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { TOKEN_EXTENSION_GUIDE_STEPS } from "../../lib/guide/token-extension-guide.constants";
  import StepGuide from "./StepGuide.svelte";
  import TokenExtensionGuideStage from "./TokenExtensionGuideStage.svelte";
</script>

<StepGuide
  toggle={t.login_extension_guide_toggle()}
  steps={TOKEN_EXTENSION_GUIDE_STEPS}
  note={t.login_extension_guide_note()}
>
  {#snippet stage(frame)}<TokenExtensionGuideStage {...frame} />{/snippet}
</StepGuide>
