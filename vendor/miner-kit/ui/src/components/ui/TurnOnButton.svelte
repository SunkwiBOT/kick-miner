<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import TextButton from "./TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "./button.constants";

  // ! Beside the text that says one setting is off: turns it on, right there.
  type TurnOnButtonPropsType = { onclick: () => void };

  let { onclick }: TurnOnButtonPropsType = $props();
</script>

<TextButton
  label={t.common_turn_on()}
  icon={IconName.CHECK}
  variant={ButtonVariant.OUTLINE}
  size={ButtonSize.SM}
  type={ButtonType.BUTTON}
  disabled={false}
  {onclick}
/>
