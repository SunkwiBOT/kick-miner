<script lang="ts">
  import type { SupportOfferType } from "../lib/points/points.utils";
  import TextButton from "./ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "./ui/button.constants";

  type SupportEnableButtonPropsType = { offer: SupportOfferType; onclick: () => void };

  let { offer, onclick }: SupportEnableButtonPropsType = $props();
</script>

<!-- ! The channel's logo right before its name, wherever the language puts the name in the label. -->
<span class="contents" data-support-enable>
  <TextButton
    label={offer.label()}
    variant={ButtonVariant.PRIMARY}
    size={ButtonSize.SM}
    type={ButtonType.BUTTON}
    disabled={false}
    {onclick}
  />
</span>
