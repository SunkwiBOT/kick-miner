<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import Icon from "./Icon.svelte";
  import RichText from "./RichText.svelte";
  import TextButton from "./TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "./button.constants";

  // ! Above a list that can grow: the order set on the page's own tab, summed up in one sentence,
  // and the button that opens that tab.
  type OrderLinePropsType = { title: string; summary: string; onopen: () => void };

  let { title, summary, onopen }: OrderLinePropsType = $props();
</script>

<div
  class="flex flex-wrap items-center gap-x-3 gap-y-2 rounded-lg border bg-card px-3 py-2.5"
  data-order-line
>
  <span class="flex min-w-0 flex-1 items-start gap-2.5 max-sm:basis-full">
    <span class="flex h-5 shrink-0 items-center text-link">
      <Icon name={IconName.LIST_ORDERED} size={16} />
    </span>
    <span class="min-w-0 text-sm leading-5">
      <span class="font-semibold">{title}</span>
      <span class="block text-hint text-muted-foreground"><RichText text={summary} /></span>
    </span>
  </span>
  <span class="ml-auto">
    <TextButton
      label={t.common_edit()}
      icon={IconName.EDIT}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.SM}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={onopen}
    />
  </span>
</div>
