<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { cn } from "$lib/utils";
  import ButtonFaces from "./ButtonFaces.svelte";
  import Tip from "./Tip.svelte";
  import {
    BUTTON_ICON_SIZES,
    BUTTON_SIZES,
    BUTTON_VARIANT_CLASSES,
    BUTTON_VARIANTS,
    ButtonSize,
    ButtonType,
    ButtonVariant,
  } from "./button.constants";
  import { IconName } from "../../lib/icons.constants";

  type ActionButtonPropsType = {
    icon: IconName;
    label: string;
    widest?: string[];
    ariaLabel?: string;
    busyLabel: string;
    busy: boolean;
    disabled: boolean;
    reason?: string;
    variant: ButtonVariant;
    size: ButtonSize;
    type: ButtonType;
    class?: string;
    // ! Also opens another tab or site: the external mark right after the label, as `TextButton` draws it.
    external?: boolean;
    describedby?: string;
    onclick?: () => unknown;
  };

  let {
    icon,
    label,
    widest,
    ariaLabel,
    busyLabel,
    busy,
    disabled,
    reason,
    variant,
    size,
    type,
    class: className,
    external = false,
    describedby,
    onclick,
  }: ActionButtonPropsType = $props();

  const iconSize = $derived(BUTTON_ICON_SIZES[size]);
</script>

{#snippet button(props: Record<string, unknown>)}
  <Button
    variant={BUTTON_VARIANTS[variant]}
    size={BUTTON_SIZES[size]}
    class={cn(BUTTON_VARIANT_CLASSES[variant], reason && "cursor-help", className)}
    type={type as "button" | "submit"}
    aria-label={ariaLabel}
    aria-busy={busy}
    aria-describedby={describedby}
    onclick={reason ? undefined : onclick}
    {...props}
    disabled={reason ? undefined : disabled || busy}
    aria-disabled={reason ? true : undefined}
  >
    <!-- ! Never cut, as no button label is: a brand's logo in it stays whole. -->
    <ButtonFaces {icon} size={iconSize} {label} {widest} {busyLabel} {busy} {external} />
  </Button>
{/snippet}

<!-- ! A reason keeps the button focusable (`aria-disabled`, not `disabled`): its tip must open on hover and focus. -->
{#if reason}
  <Tip text={reason}>
    {#snippet children(props)}{@render button(props)}{/snippet}
  </Tip>
{:else}
  {@render button({})}
{/if}
