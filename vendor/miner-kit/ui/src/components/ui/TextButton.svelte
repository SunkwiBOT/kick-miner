<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { cn } from "$lib/utils";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import { number } from "../../lib/format.utils";
  import { strong } from "../../lib/text.utils";
  import Badge from "./Badge.svelte";
  import Icon from "./Icon.svelte";
  import RichText from "./RichText.svelte";
  import Tip from "./Tip.svelte";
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
    describedby?: string;
    reason?: string;
    count?: number;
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
    describedby,
    reason,
    count,
    onclick,
  }: TextButtonPropsType = $props();

  const iconSize = $derived(BUTTON_ICON_SIZES[size]);
</script>

{#snippet button(props: Record<string, unknown>)}
  <Button
    variant={BUTTON_VARIANTS[variant]}
    size={BUTTON_SIZES[size]}
    class={cn(BUTTON_VARIANT_CLASSES[variant], reason && "cursor-help", className)}
    {type}
    aria-label={name}
    aria-describedby={describedby}
    onclick={reason ? undefined : onclick}
    {...props}
    disabled={reason ? undefined : disabled}
    aria-disabled={reason ? true : undefined}
  >
    {#if icon}<Icon name={icon} size={iconSize} />{/if}
    <RichText text={label} control={true} lead={icon} />
    {#if count !== undefined}
      <Badge text={strong(number(count))} meaning={BadgeMeaning.COUNT} />
    {/if}
    {#if external}<Icon name={IconName.EXTERNAL} size={iconSize} class="opacity-70" />{/if}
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
