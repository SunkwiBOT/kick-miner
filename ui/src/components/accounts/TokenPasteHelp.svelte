<script lang="ts">
  import { installSources } from "../../lib/browsers/browsers.constants";
  import { COOKIE_EDITOR_STORES } from "../../lib/browsers/cookie-editor.constants";
  import { t } from "../../lib/i18n/i18n.svelte";
  import CookieEditorGuide from "../guide/CookieEditorGuide.svelte";
  import ExternalButton from "../ui/ExternalButton.svelte";
  import Notice from "../ui/Notice.svelte";
  import { ButtonSize, ButtonVariant } from "../ui/button.constants";
  import { NoticeTone } from "../ui/ui.constants";
  import BrowserLogos from "./BrowserLogos.svelte";

  const sources = installSources(COOKIE_EDITOR_STORES);
</script>

<div class="flex flex-col items-start gap-2">
  {#each sources as source (source.url)}
    <ExternalButton
      url={source.url}
      label={source.label()}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.SM}
    >
      {#snippet lead()}<BrowserLogos logos={source.logos} />{/snippet}
    </ExternalButton>
  {/each}
</div>
<CookieEditorGuide />
<Notice tone={NoticeTone.INFO} text={t.login_security_note()} />
