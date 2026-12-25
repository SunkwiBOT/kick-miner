<script lang="ts">
  import type { IconName } from "../../lib/icons.constants";
  import type { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import type { TextCategoryType } from "../../lib/text.utils";
  import Badge from "../ui/Badge.svelte";

  type CampaignOverlayPropsType = {
    text: string;
    meaning: BadgeMeaning;
    icon: IconName;
    hint: string;
    categories?: TextCategoryType[];
  };

  let { text, meaning, icon, hint, categories }: CampaignOverlayPropsType = $props();
</script>

<span
  class="absolute inset-0 flex items-center justify-center bg-background/55 p-2 backdrop-blur-[3px]"
>
  <span class="flex max-w-full rounded-4xl shadow-sm">
    <Badge {text} {meaning} {icon} {hint} {categories} />
  </span>
</span>
