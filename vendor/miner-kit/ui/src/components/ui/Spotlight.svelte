<script lang="ts">
  import { spotlightState } from "../../lib/spotlight.svelte";

  // ! Longer than the exit's own CSS animation (`spotlight-out`): the ring keeps its last position
  // while it fades, instead of vanishing the instant `spotlightState.rect` clears.
  const EXIT_MS = 160;

  let rendered = $state<typeof spotlightState.rect>(null);
  let closing = $state(false);
  let hideTimeout: ReturnType<typeof setTimeout> | undefined;

  $effect(() => {
    if (spotlightState.rect) {
      clearTimeout(hideTimeout);
      rendered = spotlightState.rect;
      closing = false;
    } else if (rendered) {
      closing = true;
      hideTimeout = setTimeout(() => {
        rendered = null;
        closing = false;
      }, EXIT_MS);
    }
  });
</script>

{#if rendered}
  <div class="pointer-events-none fixed inset-0 z-[70]" data-spotlight aria-hidden="true">
    <div
      class="spotlight-ring absolute rounded-xl"
      class:spotlight-ring-out={closing}
      style:top="{rendered.top}px"
      style:left="{rendered.left}px"
      style:width="{rendered.width}px"
      style:height="{rendered.height}px"
    ></div>
  </div>
{/if}

<style>
  /* ! Motion always plays here too, whatever prefers-reduced-motion says: a short entrance and
  exit, a steady pulse while shown. The dimming is this box's own shadow, cast over the
  whole viewport (`200vmax`) so nothing but its box escapes it: no second layer with a cutout. */
  .spotlight-ring {
    box-shadow: 0 0 0 200vmax rgb(0 0 0 / 0.55);
    outline: 3px solid var(--color-warning-emphasis, #f59e0b);
    outline-offset: 2px;
    animation:
      spotlight-in 220ms ease-out,
      spotlight-pulse 1.1s ease-in-out 220ms infinite;
    transition:
      top 120ms ease-out,
      left 120ms ease-out,
      width 120ms ease-out,
      height 120ms ease-out;
  }

  .spotlight-ring-out {
    animation: spotlight-out 160ms ease-in forwards;
  }

  @keyframes spotlight-in {
    from {
      opacity: 0;
      transform: scale(1.04);
    }
  }

  @keyframes spotlight-pulse {
    50% {
      outline-offset: 8px;
      outline-color: color-mix(in srgb, var(--color-warning-emphasis, #f59e0b) 40%, transparent);
    }
  }

  @keyframes spotlight-out {
    to {
      opacity: 0;
      transform: scale(0.98);
    }
  }
</style>
