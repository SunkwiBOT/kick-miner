<script lang="ts">
  import type { ChannelType } from "../lib/bindings/ChannelType";
  import { channelUrl } from "../platform/links";
  import ChannelAvatar from "./ui/ChannelAvatar.svelte";
  import LinkPair from "./ui/LinkPair.svelte";
  import LinkTwin from "./ui/LinkTwin.svelte";
  import TextLink from "./ui/TextLink.svelte";
  import ViewerCount from "./ui/ViewerCount.svelte";
  import { LinkMark, LinkSize } from "./ui/link.constants";
  import { AvatarSize } from "./ui/picture.constants";

  // ! The stream a Drop is farmed on, pinned to the right edge of that Drop's block: its picture
  // with the LIVE badge, its name, and its viewer count under the name, the one place where the
  // count does not sit beside the name.
  type DropStreamPropsType = { channel: ChannelType };

  let { channel }: DropStreamPropsType = $props();
</script>

<span
  class="flex max-w-[45cqi] min-w-22 shrink-0 flex-col items-end gap-1.5 text-right"
  data-slot="drop-stream"
>
  <LinkPair>
    <LinkTwin target={{ url: channelUrl(channel.login) }} live={channel.live}>
      <ChannelAvatar
        url={channel.avatar_url}
        name={channel.display_name}
        size={AvatarSize.LG}
        live={channel.live}
      />
    </LinkTwin>
    <span class="flex max-w-full flex-col items-end gap-0.5">
      <TextLink
        text={channel.display_name}
        target={{ url: channelUrl(channel.login), mark: LinkMark.START }}
        size={LinkSize.MD}
      />
      {#if channel.viewers !== undefined}<ViewerCount count={channel.viewers} last />{/if}
    </span>
  </LinkPair>
</span>
