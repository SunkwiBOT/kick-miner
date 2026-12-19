<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { SITE } from "../../lib/partners.constants";
  import { siteHost, siteUrl } from "../../lib/site-account/site.utils";
  import { app } from "../../lib/state/app.svelte";
  import { strong } from "../../lib/text.utils";
  import ExternalButton from "../ui/ExternalButton.svelte";
  import Panel from "../ui/Panel.svelte";
  import { ButtonSize, ButtonVariant } from "../ui/button.constants";
  import { IconName } from "../../lib/icons.constants";

  const minutes = $derived(Math.round((app.snapshot?.catalog.interval_seconds ?? 0) / 60));
</script>

<Panel
  title={t.settings_catalog()}
  description={t.settings_catalog_text({
    domain: strong(siteHost()),
    minutes: strong(minutes),
  })}
>
  <div class="flex flex-wrap gap-2">
    <ExternalButton
      url={siteUrl()}
      label={SITE.name}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      icon={IconName.GLOBE}
    />
  </div>
</Panel>
