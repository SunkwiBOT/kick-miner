<script lang="ts">
  import { cn } from "$lib/utils";
  import type { BrowserLogoType } from "../../lib/browsers/browsers.constants";
  import { PictureExemption } from "../ui/picture.constants";
  import Tip from "../ui/Tip.svelte";

  // ! The logos of the browsers or userscript managers one way in serves, side by side; each
  // names itself to a pointer, the label beside them names the way.
  // ! `named`: each logo names itself in its tip; off inside a control that names it already.
  type BrowserLogosPropsType = {
    logos: readonly BrowserLogoType[];
    named?: boolean;
    class?: string;
  };

  let { logos, named = true, class: className }: BrowserLogosPropsType = $props();
</script>

{#snippet picture(logo: BrowserLogoType, props: Record<string, unknown>)}
  <img
    {...props}
    tabindex="-1"
    data-picture-exempt={PictureExemption.LOGO}
    class="size-4 shrink-0 object-contain select-none"
    src={logo.src}
    alt=""
    draggable="false"
  />
{/snippet}

<span class={cn("inline-flex shrink-0 items-center gap-1", className)} aria-hidden="true">
  {#each logos as logo (logo.name)}
    {#if named}
      <Tip text={logo.name}>
        {#snippet children(props)}{@render picture(logo, props)}{/snippet}
      </Tip>
    {:else}
      {@render picture(logo, {})}
    {/if}
  {/each}
</span>
