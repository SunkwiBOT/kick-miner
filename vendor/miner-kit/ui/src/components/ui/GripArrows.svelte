<script lang="ts" generics="T">
  import { cn } from "$lib/utils";
  import IconButton from "./IconButton.svelte";
  import SortableGrip from "./SortableGrip.svelte";
  import { ButtonSize, ButtonVariant } from "./button.constants";
  import { IconName } from "../../lib/icons.constants";
  import type { Sortable } from "./sortable.svelte";

  // ! The ↑ ↓ arrows around the grip of a sortable item: one step at a time, from the keyboard
  // or a tap, beside the grip's drag and number mode.
  type GripArrowsPropsType = {
    sortable: Sortable<T>;
    index: number;
    id: string;
    upLabel: string;
    downLabel: string;
    class?: string;
  };

  let { sortable, index, id, upLabel, downLabel, class: className }: GripArrowsPropsType = $props();

  let box = $state<HTMLSpanElement>();
  let stepped: -1 | 1 | null = null;

  const step = (by: -1 | 1): void => {
    stepped = by;
    sortable.move(index, index + by);
  };

  // ! A list redrawn in its new order can drop the focus of the arrow just pressed: it goes back to
  // that arrow, or to the other one once the item reached an end, unless it moved elsewhere.
  $effect(() => {
    void index;

    const by = stepped;
    const lost = !document.activeElement || document.activeElement === document.body;

    stepped = null;

    if (by === null || !box || !lost) {
      return;
    }

    const [up, down] = box.querySelectorAll<HTMLButtonElement>("button:not([data-sortable-chip])");
    const wanted = by === -1 ? up : down;

    (wanted?.disabled ? (by === -1 ? down : up) : wanted)?.focus();
  });
</script>

<span
  bind:this={box}
  class={cn("relative z-10 flex shrink-0 flex-col items-center", className)}
  data-arrows-around-grip
>
  <IconButton
    icon={IconName.ARROW_UP}
    label={upLabel}
    busy={false}
    disabled={sortable.upDisabled(index)}
    variant={ButtonVariant.GHOST}
    size={ButtonSize.SM}
    onclick={() => step(-1)}
  />
  <SortableGrip {sortable} {id} {index} />
  <IconButton
    icon={IconName.ARROW_DOWN}
    label={downLabel}
    busy={false}
    disabled={sortable.downDisabled(index)}
    variant={ButtonVariant.GHOST}
    size={ButtonSize.SM}
    onclick={() => step(1)}
  />
</span>
