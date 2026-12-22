<script lang="ts">
  import { cn } from "$lib/utils";
  import Icon from "./Icon.svelte";
  import Tip from "./Tip.svelte";
  import { buttonVariants } from "$lib/components/ui/button";
  import { BUTTON_VARIANTS, ButtonVariant } from "./button.constants";
  import { IconName } from "../../lib/icons.constants";
  import { escapeEmphasis } from "../../lib/text.utils";
  import { t } from "../../lib/i18n/i18n.svelte";

  // ! A chip's × takes its item out of the list it sits in, never deletes it: « Remove <name> »,
  // unless `label` names where it leaves (« Remove from history »).
  type ChipRemoveButtonPropsType = {
    name: string;
    iconSize: number;
    onclick: () => void;
    label?: string;
  };

  let { name, iconSize, onclick, label: named }: ChipRemoveButtonPropsType = $props();

  const label = $derived(named ?? t.confirm_remove());
</script>

<Tip text={escapeEmphasis(label)}>
  {#snippet children(props)}
    <button
      {...props}
      class={cn(
        buttonVariants({ variant: BUTTON_VARIANTS[ButtonVariant.DANGER_GHOST], size: "icon-xs" }),
        "size-5 rounded-full",
      )}
      type="button"
      aria-label={`${label} ${name}`}
      {onclick}
    >
      <Icon name={IconName.X} size={iconSize} />
    </button>
  {/snippet}
</Tip>
