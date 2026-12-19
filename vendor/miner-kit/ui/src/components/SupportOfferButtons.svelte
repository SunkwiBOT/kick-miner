<script lang="ts">
  import { IconName } from "../lib/icons.constants";
  import { t } from "../lib/i18n/i18n.svelte";
  import type { SupportOfferType } from "../lib/points/points.utils";
  import SupportEnableButton from "./SupportEnableButton.svelte";
  import TextButton from "./ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "./ui/button.constants";

  // ! The buttons that end the app's support offer sentence wherever a free place makes it.
  // `more`: the « More info » dialog, left out where the offer already shows everything it says.
  type SupportOfferButtonsPropsType = { offer: SupportOfferType; more?: boolean };

  let { offer, more = true }: SupportOfferButtonsPropsType = $props();
</script>

<span class="inline-flex flex-wrap items-center gap-2 align-middle" data-support-offer>
  <SupportEnableButton {offer} onclick={() => void offer.enable()} />
  {#if more}
    <TextButton
      label={t.overview_more_info()}
      icon={IconName.INFO}
      variant={ButtonVariant.GHOST}
      size={ButtonSize.SM}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={offer.more}
    />
  {/if}
</span>
