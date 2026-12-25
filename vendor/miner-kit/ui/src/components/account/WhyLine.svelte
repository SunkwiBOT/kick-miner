<script lang="ts">
  import { cn } from "$lib/utils";
  import type { CampaignStateViewType } from "../../lib/accounts/campaign-states.utils";
  import Icon from "../ui/Icon.svelte";
  import RichText from "../ui/RichText.svelte";
  import { badgeClasses } from "../ui/badge.constants";

  // ! One reason in a « Why? » bubble: its icon in its meaning's colour, its label, its sentence.
  type WhyLinePropsType = { view: CampaignStateViewType };

  let { view }: WhyLinePropsType = $props();
</script>

<li class="flex items-start gap-2">
  <span
    class={cn(
      "mt-0.5 inline-flex size-5 shrink-0 items-center justify-center rounded-full border",
      badgeClasses(view.meaning),
    )}
  >
    <Icon name={view.icon} size={12} />
  </span>
  <span class="flex flex-col text-sm leading-5">
    <span class="font-semibold">{view.text}</span>
    <span class="text-muted-foreground">
      <RichText text={view.hint} links={view.links} categories={view.categories} />
    </span>
  </span>
</li>
