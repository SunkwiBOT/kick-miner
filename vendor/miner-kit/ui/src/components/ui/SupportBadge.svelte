<script lang="ts">
  import { badgeVariants } from "$lib/components/ui/badge";
  import { Popover, PopoverContent, PopoverTrigger } from "$lib/components/ui/popover";
  import { cn } from "$lib/utils";
  import { IconName } from "../../lib/icons.constants";
  import { overlay } from "../../lib/state/overlay.svelte";
  import { PLATFORM_SUPPORT_BADGE } from "../../platform/support";
  import Icon from "./Icon.svelte";
  import Sparkles from "./Sparkles.svelte";
  import { BADGE_KIND_VARIANTS, BadgeKind, BadgeLook, badgeClasses } from "./badge.constants";
  import { edgeFade, overscrollWhenScrollable } from "./edge-fade.utils";
  import { MENU_EDGE_GAP } from "./menu.constants";

  let open = $state(false);
</script>

{#if PLATFORM_SUPPORT_BADGE}
  {@const support = PLATFORM_SUPPORT_BADGE}
  {@const Details = support.details}
  <Popover bind:open>
    <PopoverTrigger>
      {#snippet child({ props })}
        <button
          {...props}
          type="button"
          aria-expanded={open}
          class={cn(
            badgeVariants({ variant: BADGE_KIND_VARIANTS[BadgeKind.BADGE] }),
            badgeClasses(BadgeLook.SUPPORT),
            "relative cursor-pointer overflow-visible",
          )}
          data-support-badge
        >
          <Icon name={IconName.STAR} size={12} />
          {support.label()}
          <!-- ! The paid offer's sparkles (`Sparkles`): what the support earns is premium. -->
          <Sparkles />
        </button>
      {/snippet}
    </PopoverTrigger>
    <PopoverContent
      class="max-h-(--bits-popover-content-available-height) w-[32rem] max-w-[calc(100vw-2rem)] gap-0 p-0"
      align="start"
      collisionPadding={{
        top: MENU_EDGE_GAP,
        right: MENU_EDGE_GAP,
        left: MENU_EDGE_GAP,
        bottom: overlay.bottom + MENU_EDGE_GAP,
      }}
    >
      <!-- ! Taller than a phone's room above or below its badge: it scrolls inside the screen. -->
      <div
        class="min-h-0 overflow-y-auto p-4"
        {@attach edgeFade}
        {@attach overscrollWhenScrollable}
      >
        <h3 class="mb-2 text-base font-semibold">{support.title()}</h3>
        <Details />
      </div>
    </PopoverContent>
  </Popover>
{/if}
