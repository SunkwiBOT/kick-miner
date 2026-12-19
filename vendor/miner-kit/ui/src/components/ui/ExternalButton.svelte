<script lang="ts">
  import type { Snippet } from "svelte";

  import { Button } from "$lib/components/ui/button";
  import { cn } from "$lib/utils";
  import { EXTERNAL_LINK_REL, externalLinkOnClick, followLink } from "../../lib/links/links.utils";
  import Icon from "./Icon.svelte";
  import RichText from "./RichText.svelte";
  import {
    BUTTON_ICON_SIZES,
    BUTTON_SIZES,
    BUTTON_VARIANTS,
    BUTTON_VARIANT_CLASSES,
    ButtonSize,
    ButtonVariant,
  } from "./button.constants";
  import { IconName } from "../../lib/icons.constants";

  // ! What leads the label: an icon of the registry, or the logos of what the page serves (the
  // browsers a store installs in), drawn by the caller; none when the label's own brand logo is its
  // picture (« Vote on [logo] top.gg »).
  type ExternalButtonPropsType = {
    url: string;
    label: string;
    variant: ButtonVariant;
    size: ButtonSize;
    // ! A brand's logo as the lead icon keeps its official colour (`BrandLogoType` `tone`).
    iconClass?: string;
    ariaLabel?: string;
    class?: string;
    // ! A campaign's link goes through the catalogue by id, never through the raw `url`: the
    // backend resolves it from its own data, so a caller can never point the button anywhere else.
    follow?: (event: MouseEvent, linkUrl: string) => void;
    onfollow?: () => void;
  } & ({ icon?: IconName; lead?: never } | { icon?: never; lead: Snippet });

  let {
    url,
    label,
    variant,
    size,
    icon,
    lead,
    iconClass,
    ariaLabel,
    class: className,
    follow = followLink,
    onfollow,
  }: ExternalButtonPropsType = $props();

  const iconSize = $derived(BUTTON_ICON_SIZES[size]);
</script>

<Button
  href={url}
  rel={EXTERNAL_LINK_REL}
  variant={BUTTON_VARIANTS[variant]}
  size={BUTTON_SIZES[size]}
  class={cn("no-underline hover:no-underline", BUTTON_VARIANT_CLASSES[variant], className)}
  aria-label={ariaLabel}
  onclick={externalLinkOnClick(url, follow, onfollow)}
>
  {#if lead}{@render lead()}{:else if icon}<Icon
      name={icon}
      size={iconSize}
      class={iconClass}
    />{/if}
  <span class="truncate"><RichText text={label} control={true} lead={icon} /></span>
  <!-- ! Unlike a text link, a button that opens an external page always shows the mark. -->
  <Icon name={IconName.EXTERNAL} size={iconSize} class="opacity-70" />
</Button>
