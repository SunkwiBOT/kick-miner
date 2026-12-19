<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import TextButton from "./TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "./button.constants";

  // ! The action of a failed read's state: read it again.
  type RetryButtonPropsType = { onclick: () => unknown };

  let { onclick }: RetryButtonPropsType = $props();
</script>

<TextButton
  icon={IconName.REFRESH}
  label={t.common_retry()}
  disabled={false}
  variant={ButtonVariant.OUTLINE}
  size={ButtonSize.SM}
  type={ButtonType.BUTTON}
  {onclick}
/>
