<script lang="ts">
  import type { Snippet } from "svelte";

  import { EXTERNAL_LINK_REL, externalLinkOnClick, followLink } from "../../lib/links/links.utils";

  type ExternalAnchorPropsType = {
    url: string;
    class?: string;
    tabindex?: number;
    ariaHidden?: boolean;
    dataTwinHover?: boolean;
    onfollow?: () => void;
    onpointerenter?: () => void;
    onpointerleave?: () => void;
    onfocus?: (event: FocusEvent) => void;
    onblur?: () => void;
    children: Snippet;
  };

  let {
    url,
    class: className,
    tabindex,
    ariaHidden,
    dataTwinHover,
    onfollow,
    onpointerenter,
    onpointerleave,
    onfocus,
    onblur,
    children,
  }: ExternalAnchorPropsType = $props();
</script>

<a
  class={className}
  href={url}
  rel={EXTERNAL_LINK_REL}
  {tabindex}
  aria-hidden={ariaHidden || undefined}
  data-twin-hover={dataTwinHover || undefined}
  onclick={externalLinkOnClick(url, followLink, onfollow)}
  {onpointerenter}
  {onpointerleave}
  {onfocus}
  {onblur}
>
  {@render children()}
</a>
