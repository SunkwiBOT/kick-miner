<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { app } from "../../lib/state/app.svelte";
  import { strong } from "../../lib/text.utils";
  import { minutesOf } from "../../lib/site-account/site-account.utils";
  import RichText from "../ui/RichText.svelte";

  // ! How often the catalogue is read now: the miner's own pace signed in, the public API's
  // anonymous allowance otherwise.
  const minutes = $derived(minutesOf(app.snapshot?.catalog.interval_seconds ?? 0));
  const signedInMinutes = $derived(minutesOf(app.snapshot?.catalog.cadence_seconds ?? 0));
</script>

{#if minutes > signedInMinutes && signedInMinutes > 0}
  <span data-catalogue-cadence={minutes}>
    <RichText
      text={t.catalogue_cadence_slower({
        minutes: strong(minutes),
        signedInMinutes: strong(signedInMinutes),
      })}
    />
  </span>
{:else if minutes > 0}
  <span class="whitespace-nowrap" data-catalogue-cadence={minutes}>
    <RichText text={t.catalogue_cadence({ minutes: strong(minutes) })} />
  </span>
{/if}
