<script lang="ts">
  import type { ChannelType } from "../../lib/bindings/ChannelType";
  import { categoryArt, categoryPageUrl } from "../../lib/catalogue/categories.utils";
  import ChannelAvatar from "../ui/ChannelAvatar.svelte";
  import CategoryName from "../ui/CategoryName.svelte";
  import ViewerCount from "../ui/ViewerCount.svelte";
  import { AvatarSize, ThumbSize } from "../ui/picture.constants";

  type StreamerChannelCardPropsType = {
    channel: ChannelType | null;
    name: string;
  };

  let { channel, name }: StreamerChannelCardPropsType = $props();
</script>

<div class="flex items-center gap-3 rounded-lg border bg-muted/40 p-3">
  <ChannelAvatar
    url={channel?.avatar_url}
    {name}
    size={AvatarSize.LG}
    live={channel?.live === true}
  />
  <div class="flex min-w-0 flex-1 flex-col gap-0.5">
    <span class="flex min-w-0 items-center gap-1.5">
      <span class="truncate font-semibold">{name}</span>
      {#if channel?.live && channel.viewers !== undefined}<span class="text-xs">
          <ViewerCount count={channel.viewers} />
        </span>{/if}
    </span>
    {#if channel?.live && channel.category}
      <span class="flex min-w-0 items-center gap-2 text-xs text-muted-foreground">
        <CategoryName
          name={channel.category.name}
          url={categoryPageUrl(channel.category.name, channel.category.slug)}
          art={categoryArt(channel.category.name, channel.category.box_art_url)}
          size={ThumbSize.XS}
        />
      </span>
    {/if}
  </div>
</div>
