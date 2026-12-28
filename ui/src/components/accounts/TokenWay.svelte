<script lang="ts">
  import type { Snippet } from "svelte";

  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import { installSources } from "../../lib/browsers/browsers.constants";
  import type { StoreUrlsType } from "../../lib/browsers/store-browser.constants";
  import { t } from "../../lib/i18n/i18n.svelte";
  import Badge from "../ui/Badge.svelte";
  import ExternalButton from "../ui/ExternalButton.svelte";
  import RichText from "../ui/RichText.svelte";
  import { ButtonSize, ButtonVariant } from "../ui/button.constants";
  import BrowserLogos from "./BrowserLogos.svelte";

  // ! One of the extensions that copy the token: what to do, where it installs from, and its guide.
  type TokenWayPropsType = {
    title: string;
    intro: string;
    stores: StoreUrlsType;
    recommended?: boolean;
    guide: Snippet;
  };

  let { title, intro, stores, recommended = false, guide }: TokenWayPropsType = $props();

  const sources = $derived(installSources(stores));
</script>

<section class="flex min-w-0 flex-col gap-3" aria-label={title} data-token-way>
  <div class="flex flex-wrap items-center gap-2">
    <h3 class="text-sm font-semibold">{title}</h3>
    {#if recommended}<Badge text={t.login_recommended()} meaning={BadgeMeaning.SELECTED} />{/if}
  </div>
  <p class="text-hint text-muted-foreground"><RichText text={intro} /></p>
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
  {@render guide()}
</section>
