<script lang="ts">
  import { cn } from "$lib/utils";
  import { BrandTermKind, type BrandTermType } from "../../lib/brands/brand-terms.utils";
  import { siteHost } from "../../lib/site-account/site.utils";
  import { addressTarget } from "./address-target.svelte";
  import BrandLogo from "./BrandLogo.svelte";
  import TextLink from "./TextLink.svelte";
  import { LINK_TONES, LinkMark, LinkSize, LinkTone } from "./link.constants";
  import { INLINE_PICTURE_CLASSES, INLINE_PICTURE_GAP_CLASSES } from "./ui.constants";

  type BrandLinkPropsType = { term: BrandTermType; mark: LinkMark };

  let { term, mark }: BrandLinkPropsType = $props();

  const target = addressTarget();
</script>

{#snippet logo()}
  {#if term.kind === BrandTermKind.BRAND}<BrandLogo logo={term.brand.logo} />{/if}
{/snippet}

<!-- ! The one way a sentence draws our brands, every one underlined and bold with the external icon on
hover or focus: a brand with its logo and its name, a site's address and « the extension » without a
logo. A product with no site yet keeps its logo and bold name, without a link.
The `data-brand*` attributes are what the brand guard finds them by. -->
{#if term.kind === BrandTermKind.BRAND}
  {@const url = term.brand.url}
  <span class="contents" data-brand={term.brand.name}>
    {#if url === null}
      <span
        class={cn(
          "inline-flex items-baseline align-baseline whitespace-nowrap",
          INLINE_PICTURE_GAP_CLASSES,
        )}
      >
        <span class={INLINE_PICTURE_CLASSES}>{@render logo()}</span><strong
          class={LINK_TONES[LinkTone.STRONG]}
        >
          {term.text}
        </strong>
      </span>
    {:else}
      <TextLink text={term.text} target={{ url, mark }} size={LinkSize.MD} lead={logo} />
    {/if}
  </span>
{:else if term.kind === BrandTermKind.ADDRESS}
  {@const url = new URL(term.url).host === siteHost() ? (target?.() ?? term.url) : term.url}
  <span class="contents" data-brand-address>
    <TextLink text={term.text} target={{ url, mark }} size={LinkSize.MD} />
  </span>
{:else}
  <span class="contents" data-brand-extension>
    <TextLink text={term.text} target={{ url: term.url, mark }} size={LinkSize.MD} />
  </span>
{/if}
