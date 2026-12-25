<script lang="ts">
  import type { HTMLAttributes } from "svelte/elements";

  import { cn } from "$lib/utils";
  import Icon from "./Icon.svelte";
  import RichText from "./RichText.svelte";
  import TextButton from "./TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "./button.constants";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import type { TextLinkType } from "../../lib/text.utils";

  // ! What the account's settings leave off, said where it would show, with the way to that setting;
  // where one switch alone does it, its button turns that switch on.
  type FeatureOffPropsType = Omit<HTMLAttributes<HTMLDivElement>, "title"> & {
    icon: IconName;
    title: string;
    text: string;
    // ! What its text names (`linkMarker`), in order: the way to each.
    links?: TextLinkType[];
    action: string;
    onaction: () => void;
    turnOn?: () => void;
    // ! One module among others (the overview's places) rather than a whole tab.
    compact?: boolean;
  };

  let {
    icon,
    title,
    text,
    links,
    action,
    onaction,
    turnOn,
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
  <p class="max-w-[52ch] text-hint text-muted-foreground">
    <RichText {text} {links} />
  </p>
  <TextButton
    label={turnOn ? t.common_turn_on() : action}
    icon={turnOn ? IconName.CHECK : IconName.SETTINGS}
    variant={ButtonVariant.PRIMARY}
    size={compact ? ButtonSize.SM : ButtonSize.MD}
    type={ButtonType.BUTTON}
    disabled={false}
    onclick={turnOn ?? onaction}
  />
</div>
