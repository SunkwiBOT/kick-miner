<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { cn } from "$lib/utils";
  import Icon from "./Icon.svelte";
  import Spinner from "./Spinner.svelte";
  import Tip from "./Tip.svelte";
  import {
    BUTTON_VARIANTS,
    BUTTON_VARIANT_CLASSES,
    ButtonSize,
    ButtonVariant,
    ICON_BUTTON_ICON_SIZES,
    ICON_BUTTON_SIZES,
  } from "./button.constants";
  import { IconName } from "../../lib/icons.constants";
  import { escapeEmphasis } from "../../lib/text.utils";

  type IconButtonPropsType = {
    icon: IconName;
    label: string;
    // ! Several texts are parts of one line, as in `Tip`.
    tooltip?: string | string[];
    busy: boolean;
    disabled: boolean;
    // ! Disabled through `aria-disabled`, not `disabled`: the tip must still open on hover and focus.
    reason?: string;
    variant: ButtonVariant;
    size: ButtonSize;
    expanded?: boolean;
    // ! A toggle (a style of a toolbar): whether it is on.
    pressed?: boolean;
    // ! It opens a dialog.
    popup?: boolean;
    class?: string;
    onclick: () => unknown;
  };

  let {
    icon,
    label,
    tooltip,
    busy,
    disabled,
    reason,
    variant,
    size,
    expanded,
    pressed,
    popup = false,
    class: className,
    onclick,
  }: IconButtonPropsType = $props();

  const iconSize = $derived(ICON_BUTTON_ICON_SIZES[size]);
</script>

<Tip text={reason ?? [tooltip ?? label].flat().map(escapeEmphasis)}>
  {#snippet children(props)}
    <Button
      {...props}
      variant={BUTTON_VARIANTS[variant]}
      size={ICON_BUTTON_SIZES[size]}
      class={cn(BUTTON_VARIANT_CLASSES[variant], reason && "cursor-help", className)}
      type="button"
      aria-label={label}
      disabled={reason ? undefined : disabled || busy}
      aria-disabled={reason ? true : undefined}
      aria-busy={busy}
      aria-expanded={expanded}
      aria-pressed={pressed}
      aria-haspopup={popup ? "dialog" : undefined}
      onclick={reason ? undefined : onclick}
    >
      {#if busy}<Spinner size={iconSize} />{:else}<Icon name={icon} size={iconSize} />{/if}
    </Button>
  {/snippet}
</Tip>
