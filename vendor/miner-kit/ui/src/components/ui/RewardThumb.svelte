<script lang="ts">
  import type { RewardType } from "../../lib/catalogue/campaign.utils";
  import Thumb from "./Thumb.svelte";
  import { PictureKind, type ThumbSize } from "./picture.constants";

  type RewardThumbPropsType = { item: RewardType; size: ThumbSize };

  let { item, size }: RewardThumbPropsType = $props();
</script>

<Thumb
  src={item.drop.benefits.at(0)?.image_url}
  kind={PictureKind.TILE}
  {size}
  fallback={{ name: item.drop.benefits.at(0)?.name ?? item.drop.name }}
/>
