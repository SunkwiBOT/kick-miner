<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import Icon from "./Icon.svelte";
  import Tip from "./Tip.svelte";
  import { BRAND_TEXT_CLASS } from "../../platform/platform.constants";
  import { IconName } from "../../lib/icons.constants";
</script>

<Tip text={t.search_verified()}>
  {#snippet children(props)}
    <span
      {...props}
      class={["inline-flex shrink-0", BRAND_TEXT_CLASS]}
      role="img"
      aria-label={t.search_verified()}
    >
      <Icon name={IconName.VERIFIED} size={16} />
    </span>
  {/snippet}
</Tip>
