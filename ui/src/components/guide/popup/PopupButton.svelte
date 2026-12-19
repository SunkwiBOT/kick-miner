<script lang="ts">
  import type { Component } from "svelte";

  import { Button } from "$lib/components/ui/button";
  import { cn } from "$lib/utils";
  import {
    BUTTON_ICON_SIZES,
    BUTTON_SIZES,
    BUTTON_VARIANTS,
    BUTTON_VARIANT_CLASSES,
    ButtonSize,
    ButtonVariant,
  } from "../../ui/button.constants";

  // ! A button of the guide's drawing of the popup: the kit's `TextButton` look, with a Lucide
  // icon of its own. `action` names the control the guide's pointer rests on.
  type PopupButtonPropsType = {
    label: string;
    icon: Component<{ size?: number }>;
    action: string;
    variant: ButtonVariant;
    size: ButtonSize;
    class?: string;
  };

  let {
    label,
    icon: IconComponent,
    action,
    variant,
    size,
    class: className,
  }: PopupButtonPropsType = $props();
</script>

<Button
  variant={BUTTON_VARIANTS[variant]}
  size={BUTTON_SIZES[size]}
  class={cn(BUTTON_VARIANT_CLASSES[variant], className)}
  type="button"
  tabindex={-1}
  data-action={action}
>
  <IconComponent size={BUTTON_ICON_SIZES[size]} />
  {label}
</Button>
