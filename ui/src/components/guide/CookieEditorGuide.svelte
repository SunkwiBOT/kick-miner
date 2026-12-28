<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { COOKIE_EDITOR_NAME } from "../../lib/browsers/cookie-editor.constants";
  import { COOKIE_EDITOR_GUIDE_STEPS } from "../../lib/guide/cookie-editor-guide.constants";
  import CookieEditorGuideStage from "./CookieEditorGuideStage.svelte";
  import StepGuide from "./StepGuide.svelte";

  type CookieEditorGuidePropsType = { open?: boolean };

  let { open = false }: CookieEditorGuidePropsType = $props();
</script>

<StepGuide
  toggle={t.login_extension_guide_toggle()}
  steps={COOKIE_EDITOR_GUIDE_STEPS}
  note={t.login_extension_guide_note({ name: COOKIE_EDITOR_NAME })}
  {open}
>
  {#snippet stage(frame)}<CookieEditorGuideStage {...frame} />{/snippet}
</StepGuide>
