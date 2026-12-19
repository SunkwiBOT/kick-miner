<script lang="ts">
  import type { HTMLAttributes } from "svelte/elements";

  import { cn } from "$lib/utils";
  import Icon from "./Icon.svelte";
  import RichText from "./RichText.svelte";
  import TextButton from "./TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "./button.constants";
  import { IconName } from "../../lib/icons.constants";

  // ! What the account's settings leave off, said where it would show, with the way to that setting.
  type FeatureOffPropsType = Omit<HTMLAttributes<HTMLDivElement>, "title"> & {
    icon: IconName;
    title: string;
    text: string;
    action: string;
    onaction: () => void;
    // ! One module among others (the overview's places) rather than a whole tab.
    compact?: boolean;
  };

  let {
    icon,
    title,
    text,
    action,
    onaction,
    compact = false,
    class: className,
    ...rest
  }: FeatureOffPropsType = $props();
</script>

<div
  {...rest}
  class={cn(
    "flex flex-col items-center rounded-xl border border-dashed text-center",
    compact ? "gap-2 px-5 py-5" : "gap-3 px-6 py-12",
    className,
  )}
  data-feature-off
>
  <span
    class="inline-flex size-10 items-center justify-center rounded-full bg-muted text-muted-foreground"
  >
    <Icon name={icon} size={20} />
  </span>
  <strong class="text-base">{title}</strong>
  <p class="max-w-[52ch] text-hint text-muted-foreground"><RichText {text} /></p>
  <TextButton
    label={action}
    icon={IconName.SETTINGS}
    variant={ButtonVariant.PRIMARY}
    size={compact ? ButtonSize.SM : ButtonSize.MD}
    type={ButtonType.BUTTON}
    disabled={false}
    onclick={onaction}
  />
</div>
