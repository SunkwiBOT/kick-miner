<script lang="ts">
  import type { Snippet } from "svelte";
  import { Card } from "$lib/components/ui/card";
  import { Checkbox } from "$lib/components/ui/checkbox";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { holdBottom } from "../../lib/state/overlay.svelte";
  import RichText from "./RichText.svelte";
  import TextButton from "./TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "./button.constants";

  // ! Every « select / edit » mode's own bar, pinned to the page's bottom: what is ticked, the
  // actions on it, « Cancel » and « Done ». `count` is the sentence saying what is ticked.
  type SelectionBarPropsType = {
    chosen: number;
    total: number;
    count: string;
    onall: (all: boolean) => void;
    actions: Snippet;
    oncancel: () => void;
    ondone: () => void;
    [data: `data-${string}`]: boolean | string;
  };

  let { chosen, total, count, onall, actions, oncancel, ondone, ...data }: SelectionBarPropsType =
    $props();

  let bar = $state<HTMLElement | null>(null);

  $effect(() => (bar ? holdBottom(bar) : undefined));

  const all = $derived(total > 0 && chosen === total);
</script>

<Card
  bind:ref={bar}
  class="sticky bottom-0 z-10 mt-auto flex-row flex-wrap items-center gap-2 px-4 py-3 shadow-lg ring-2 ring-primary"
  role="toolbar"
  aria-label={t.selection_actions()}
  data-selection-bar
  {...data}
>
  <label class="flex items-center gap-2 pr-1 text-hint font-medium">
    <Checkbox
      checked={all}
      indeterminate={chosen > 0 && !all}
      aria-label={t.common_select_all()}
      onCheckedChange={() => onall(!all)}
    />
    <span class="whitespace-nowrap tabular-nums"><RichText text={count} /></span>
  </label>
  <span class="mx-1 h-6 w-px bg-border max-sm:hidden" aria-hidden="true"></span>
  {@render actions()}
  <div class="ml-auto flex gap-2">
    <TextButton
      label={t.common_cancel()}
      icon={IconName.X}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={oncancel}
    />
    <TextButton
      label={t.selection_done()}
      icon={IconName.CHECK}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={ondone}
    />
  </div>
</Card>
