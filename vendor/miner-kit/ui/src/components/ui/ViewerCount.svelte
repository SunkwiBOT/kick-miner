<script lang="ts">
  import { liveCount, number } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import Icon from "./Icon.svelte";
  import RichText from "./RichText.svelte";
  import { IconName } from "../../lib/icons.constants";

  type ViewerCountPropsType = { count: number; last?: boolean };

  let { count, last = false }: ViewerCountPropsType = $props();

  const VIEWER_DIGITS = 5;
  const CHIP_CLASSES =
    "col-start-1 row-start-1 inline-flex shrink-0 items-center gap-1 justify-self-start font-semibold text-live-emphasis tabular-nums";

  const live = $derived(liveCount(count, VIEWER_DIGITS, (viewers) => viewers));
</script>

{#snippet chip()}
  <span class={CHIP_CLASSES} data-viewer-count>
    <Icon name={IconName.VIEWERS} size={14} />
    <span aria-hidden="true"><RichText text={live.text} /></span>
    <span class="sr-only">{t.common_viewers({ count, formattedCount: number(count) })}</span>
  </span>
{/snippet}

<!-- ! The room of the longest count is kept outside the chip, whose ground over a picture hugs the
count shown (`media.css`). -->
{#if last}{@render chip()}{:else}<span class="inline-grid shrink-0">
    {@render chip()}
    {#each live.widest as text (text)}
      <span class={["invisible", CHIP_CLASSES]} aria-hidden="true" data-viewer-room>
        <Icon name={IconName.VIEWERS} size={14} />
        <RichText {text} />
      </span>
    {/each}
  </span>{/if}
