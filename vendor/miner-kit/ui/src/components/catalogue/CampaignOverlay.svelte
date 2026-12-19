<script lang="ts">
  import type { IconName } from "../../lib/icons.constants";
  import type { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import Badge from "../ui/Badge.svelte";
  import { BADGE_BACKDROP_CLASSES } from "../ui/badge.constants";

  type CampaignOverlayPropsType = {
    text: string;
    meaning: BadgeMeaning;
    icon: IconName;
    hint: string;
  };

  let { text, meaning, icon, hint }: CampaignOverlayPropsType = $props();
</script>

<span
  class="absolute inset-0 flex items-center justify-center bg-background/55 p-2 backdrop-blur-[3px]"
>
  <span class="{BADGE_BACKDROP_CLASSES} shadow-sm">
    <Badge {text} {meaning} {icon} {hint} />
  </span>
</span>
