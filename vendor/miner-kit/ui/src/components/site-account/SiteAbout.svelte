<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { siteHost } from "../../lib/site-account/site.utils";
  import { strong } from "../../lib/text.utils";
  import RichText from "../ui/RichText.svelte";
  import SiteBenefits from "./SiteBenefits.svelte";
</script>

<p class="text-sm text-muted-foreground" data-account-site-role>
  <RichText text={t.account_site_role({ domain: strong(siteHost()) })} />
</p>
<SiteBenefits />
