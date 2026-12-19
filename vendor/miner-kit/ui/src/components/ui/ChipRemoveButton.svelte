<script lang="ts">
  import { cn } from "$lib/utils";
  import Icon from "./Icon.svelte";
  import Tip from "./Tip.svelte";
  import { buttonVariants } from "$lib/components/ui/button";
  import { BUTTON_VARIANTS, ButtonVariant } from "./button.constants";
  import { IconName } from "../../lib/icons.constants";
  import { escapeEmphasis } from "../../lib/text.utils";

  type ChipRemoveButtonPropsType = {
    label: string;
    name: string;
    iconSize: number;
    onclick: () => void;
  };

  let { label, name, iconSize, onclick }: ChipRemoveButtonPropsType = $props();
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
