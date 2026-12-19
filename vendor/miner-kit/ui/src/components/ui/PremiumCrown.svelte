<script lang="ts">
  // ! The sites' premium icon, their `PremiumCrown`'s small drawing: it floats, tilted one way then
  // the other, its balls lagging a little.
  import { cn } from "$lib/utils";

  type PremiumCrownPropsType = { class?: string };

  let { class: className }: PremiumCrownPropsType = $props();

  const BODY = "M14 46 11 23 21.5 33 32 16 42.5 33 53 23 50 46Z";
  const uid = $props.id();
  // ! One clip per crown: several share a page.
  const clipId = `premium-crown-${uid}`;
</script>

<svg
  class={cn("overflow-visible", className)}
  viewBox="0 0 64 64"
  fill="none"
  aria-hidden="true"
  data-slot="premium-crown"
>
  <defs>
    <clipPath id={clipId}><path d={BODY} /></clipPath>
  </defs>
  <g class="origin-[32px_44px] animate-crown-float [transform-box:view-box]">
    <g class="animate-crown-lag [transform-box:view-box]">
      <path
        class="stroke-crown-ink"
        d="M11.4 24 10 15M32 17V8M52.6 24 54 15"
        stroke-linecap="round"
        stroke-width="6"
      />
      <g class="fill-crown-bright stroke-crown-ink" stroke-width="4">
        <circle cx="10" cy="13" r="4.6" />
        <circle cx="32" cy="6.4" r="4.6" />
        <circle cx="54" cy="13" r="4.6" />
      </g>
    </g>
    <path class="fill-crown-gold" d={BODY} />
    <path
      class="fill-crown-shade"
      clip-path="url(#{clipId})"
      d="M6 40 21.5 37 32 41.5 42.5 37 58 40V50H6Z"
    />
    <path class="stroke-crown-ink" d={BODY} stroke-linejoin="round" stroke-width="6" />
    <rect
      class="fill-crown-gold stroke-crown-ink"
      height="9"
      rx="4.5"
      stroke-width="5"
      width="45"
      x="9.5"
      y="49.5"
    />
  </g>
</svg>
