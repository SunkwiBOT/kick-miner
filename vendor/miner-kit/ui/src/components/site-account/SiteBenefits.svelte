<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { siteBenefits } from "../../lib/site-account/site-account.utils";
  import { app } from "../../lib/state/app.svelte";
  import Icon from "../ui/Icon.svelte";
  import RichText from "../ui/RichText.svelte";

  // ! Beside a sign-in only (its dialog, the welcome, the settings): a banner stays one line.
  const benefits = $derived(
    siteBenefits(
      app.snapshot?.catalog.cadence_seconds ?? 0,
      app.snapshot?.catalog.interval_seconds ?? 0,
    ),
  );
</script>

<div class="flex flex-col gap-1.5 text-sm" data-site-benefits>
  <span class="font-medium text-foreground">{t.account_benefits_title()}</span>
  <ul class="flex flex-col gap-1">
    {#each benefits as benefit (benefit)}
      <li class="flex items-center gap-1.5">
        <Icon name={IconName.CHECK} size={14} />
        <span class="min-w-0"><RichText text={benefit} /></span>
      </li>
    {/each}
  </ul>
</div>
