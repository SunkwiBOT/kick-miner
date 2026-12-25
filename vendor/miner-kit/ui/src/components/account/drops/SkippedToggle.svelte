<script lang="ts">
  import { skippedList, toggleSkipped } from "../../../lib/accounts/skipped-shown.svelte";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import TextButton from "../../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";

  type SkippedTogglePropsType = { count: number };

  let { count }: SkippedTogglePropsType = $props();
</script>

{#if count > 0}
  <TextButton
    label={skippedList.shown ? t.queue_skipped_hide() : t.queue_skipped_show()}
    icon={skippedList.shown ? IconName.EYE_OFF : IconName.EYE}
    {count}
    variant={ButtonVariant.OUTLINE}
    size={ButtonSize.SM}
    type={ButtonType.BUTTON}
    disabled={false}
    onclick={toggleSkipped}
  />
{/if}
