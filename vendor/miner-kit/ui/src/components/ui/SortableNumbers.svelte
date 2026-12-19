<script lang="ts" generics="T">
  import RichText from "./RichText.svelte";
  import TextButton from "./TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "./button.constants";
  import { number } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { strong } from "../../lib/text.utils";
  import type { Sortable } from "./sortable.svelte";

  // ! Under a sortable list or grid: the number mode's bar, held at the bottom of the screen while
  // it is on, and what a screen reader hears of every move.
  type SortableNumbersPropsType = { sortable: Sortable<T> };

  let { sortable }: SortableNumbersPropsType = $props();
</script>

{#if sortable.numbering}
  <div
    class="sticky bottom-0 z-20 flex flex-wrap items-center gap-2 border-t border-primary/40 bg-popover/95 px-3 py-2 backdrop-blur"
    role="group"
    aria-label={t.reorder_numbers()}
    data-sortable-bar
  >
    <span class="min-w-0 flex-1 text-xs text-muted-foreground">
      {#if sortable.moved > 0}
        <RichText
          text={t.reorder_moved({
            count: strong(number(sortable.moved)),
            save: strong(t.common_save()),
          })}
        />
      {:else if sortable.span}
        <!-- ! A position is a place to type, not a value: plain, unlike the app's other numbers. -->
        {t.reorder_type_position({ from: sortable.span[0], to: sortable.span[1] })}
      {/if}
    </span>
    <TextButton
      label={t.common_cancel()}
      icon={IconName.UNDO}
      variant={ButtonVariant.GHOST}
      size={ButtonSize.SM}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={() => sortable.cancel()}
    />
    <TextButton
      label={t.common_save()}
      icon={IconName.CHECK}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.SM}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={() => sortable.save()}
    />
  </div>
{/if}
<span class="sr-only" aria-live="polite">{sortable.announcement}</span>
