<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { cn } from "$lib/utils";
  import type { HomeAssistantAppPage } from "../../lib/home-assistant/home-assistant.constants";
  import { appPageUrl, servedByIngress } from "../../lib/home-assistant/home-assistant.utils";
  import { IconName } from "../../lib/icons.constants";
  import Icon from "../ui/Icon.svelte";
  import {
    BUTTON_ICON_SIZES,
    BUTTON_SIZES,
    BUTTON_VARIANTS,
    BUTTON_VARIANT_CLASSES,
    ButtonSize,
    ButtonVariant,
  } from "../ui/button.constants";

  type HomeAssistantPageButtonPropsType = {
    slug: string;
    page: HomeAssistantAppPage;
    label: string;
    class?: string;
  };

  let { slug, page, label, class: className }: HomeAssistantPageButtonPropsType = $props();

  const size = ButtonSize.MD;
  const variant = ButtonVariant.OUTLINE;
  const iconSize = BUTTON_ICON_SIZES[size];
</script>

{#if servedByIngress()}
  <!-- ! `_top`: the dashboard is Home Assistant's ingress frame, the page replaces Home Assistant's whole view. -->
  <Button
    href={appPageUrl(slug, page)}
    target="_top"
    variant={BUTTON_VARIANTS[variant]}
    size={BUTTON_SIZES[size]}
    class={cn(
      "self-start no-underline hover:no-underline",
      BUTTON_VARIANT_CLASSES[variant],
      className,
    )}
  >
    <span class="truncate">{label}</span>
    <Icon name={IconName.EXTERNAL} size={iconSize} class="opacity-70" />
  </Button>
{/if}
