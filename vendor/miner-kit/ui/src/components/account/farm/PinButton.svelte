<script lang="ts">
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import IconButton from "../../ui/IconButton.svelte";
  import { ButtonSize, ButtonVariant } from "../../ui/button.constants";
  import { PRESSED_CLASSES } from "../../ui/ui.constants";

  type PinButtonPropsType = { pinned: boolean; onclick: () => void };

  let { pinned, onclick }: PinButtonPropsType = $props();

  const label = $derived(pinned ? t.pin_unpin() : t.pin_pin());
</script>

<!-- ! A pinned campaign's pin is coloured on a tint, an unpinned one plain: never struck through. -->
<IconButton
  icon={IconName.PIN}
  {label}
  tooltip={[label, t.pin_rule()]}
  pressed={pinned}
  class={pinned ? PRESSED_CLASSES : undefined}
  busy={false}
  disabled={false}
  variant={ButtonVariant.GHOST}
  size={ButtonSize.SM}
  {onclick}
/>
