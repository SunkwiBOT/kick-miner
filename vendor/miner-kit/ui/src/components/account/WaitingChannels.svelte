<script lang="ts">
  import { streamerView } from "../../lib/accounts/streamer-view.utils";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import List from "../ui/List.svelte";
  import ListRow from "../ui/ListRow.svelte";
  import ChannelAvatar from "../ui/ChannelAvatar.svelte";
  import LinkPair from "../ui/LinkPair.svelte";
  import LinkTwin from "../ui/LinkTwin.svelte";
  import RichText from "../ui/RichText.svelte";
  import TextLink from "../ui/TextLink.svelte";
  import { channelUrl } from "../../platform/links";
  import { number } from "../../lib/format.utils";
  import { LinkMark, LinkSize } from "../ui/link.constants";
  import { AvatarSize } from "../ui/picture.constants";
  import { QUEUE_PREVIEW } from "./account.constants";

  // ! The channels of the account's list that are live but wait for a points place, in the list's
  // order.
  type WaitingChannelsPropsType = { account: AccountSnapshotType; empty: string };

  let { account, empty }: WaitingChannelsPropsType = $props();

  const waiting = $derived(
    account.settings.channel_points.streamers.flatMap((entry) => {
      const view = streamerView(account, entry.login);
      const channel = view?.channel;

      return entry.enabled && view && channel?.live && !view.watching ? [channel] : [];
    }),
  );
</script>

{#if waiting.length > 0}
  <List>
    {#each waiting.slice(0, QUEUE_PREVIEW) as channel, index (channel.login)}
      {@const url = channelUrl(channel.login)}
      <LinkPair>
        <ListRow
          title={channel.display_name}
          details={channel.category ? [channel.category.name] : []}
          muted={false}
        >
          {#snippet lead()}
            <span
              class="w-4 shrink-0 text-right text-xs text-muted-foreground tabular-nums"
              data-row-rank={index + 1}
            >
              {number(index + 1)}
            </span>
            <LinkTwin target={{ url }} live={channel.live}>
              <ChannelAvatar
                url={channel.avatar_url}
                name={channel.display_name}
                size={AvatarSize.MD}
                live={channel.live}
              />
            </LinkTwin>
          {/snippet}
          {#snippet heading()}
            <TextLink
              text={channel.display_name}
              target={{ url, mark: LinkMark.END }}
              size={LinkSize.MD}
            />
          {/snippet}
        </ListRow>
      </LinkPair>
    {/each}
  </List>
{:else}
  <p class="text-hint text-muted-foreground" data-waiting-empty><RichText text={empty} /></p>
{/if}
