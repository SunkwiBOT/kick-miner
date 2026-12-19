<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { cn } from "$lib/utils";
  import Icon from "./Icon.svelte";
  import RichText from "./RichText.svelte";
  import {
    BUTTON_ICON_SIZES,
    BUTTON_SIZES,
    BUTTON_VARIANTS,
    BUTTON_VARIANT_CLASSES,
    ButtonSize,
    ButtonType,
    ButtonVariant,
  } from "./button.constants";
  import { IconName } from "../../lib/icons.constants";

  type TextButtonPropsType = {
    label: string;
    name?: string;
    // ! None when the label's own brand logo is its picture (« Turn on [logo] DropsAlerts »).
    icon?: IconName;
    variant: ButtonVariant;
    size: ButtonSize;
    type: ButtonType;
    disabled: boolean;
    class?: string;
    // ! Opens another tab or site: the external mark right after the label, as `ExternalButton` draws it.
    external?: boolean;
    onclick?: () => unknown;
  };

  let {
    label,
    name,
    icon,
    variant,
    size,
    type,
    disabled,
    class: className,
    external = false,
    onclick,
  }: TextButtonPropsType = $props();

  const iconSize = $derived(BUTTON_ICON_SIZES[size]);
</script>

<Button
  variant={BUTTON_VARIANTS[variant]}
  size={BUTTON_SIZES[size]}
  class={cn(BUTTON_VARIANT_CLASSES[variant], className)}
  {type}
  aria-label={name}
  {disabled}
  {onclick}
>
  {#if icon}<Icon name={icon} size={iconSize} />{/if}
  <RichText text={label} control={true} lead={icon} />
  {#if external}<Icon name={IconName.EXTERNAL} size={iconSize} class="opacity-70" />{/if}
</Button>
