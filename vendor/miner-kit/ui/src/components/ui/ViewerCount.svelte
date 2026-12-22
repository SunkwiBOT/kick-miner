<script lang="ts">
  import { liveCount, number } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import Icon from "./Icon.svelte";
  import LiveText from "./LiveText.svelte";
  import { IconName } from "../../lib/icons.constants";
  import Value from "./Value.svelte";
  import { TINTED_VALUE_CLASSES } from "./ui.constants";

  type ViewerCountPropsType = { count: number; last?: boolean };

  let { count, last = false }: ViewerCountPropsType = $props();

  const VIEWER_DIGITS = 5;

  const live = $derived(liveCount(count, VIEWER_DIGITS, (viewers) => viewers));
</script>

<span
  class={[
    "inline-flex shrink-0 items-center gap-1 font-semibold text-live-emphasis tabular-nums",
    TINTED_VALUE_CLASSES,
  ]}
  data-viewer-count
>
  <Icon name={IconName.VIEWERS} size={14} />
  <span aria-hidden="true">
    {#if last}<Value text={number(count)} />{:else}<LiveText {live} />{/if}
  </span>
  <span class="sr-only">{t.common_viewers({ count, formattedCount: number(count) })}</span>
</span>
