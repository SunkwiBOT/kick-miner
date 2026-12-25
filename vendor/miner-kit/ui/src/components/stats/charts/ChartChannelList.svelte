<script lang="ts">
  import { cn } from "$lib/utils";
  import { INLINE_PICTURE_GAP_CLASSES } from "../../ui/ui.constants";
  import type { StreamerPointsType } from "../../../lib/bindings/StreamerPointsType";
  import { knownChannels } from "../../../lib/channels/channels.svelte";
  import { number } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { strong } from "../../../lib/text.utils";
  import ChannelAvatar from "../../ui/ChannelAvatar.svelte";
  import PointsAmount from "../../ui/PointsAmount.svelte";
  import RichText from "../../ui/RichText.svelte";
  import { AvatarSize } from "../../ui/picture.constants";

  type ChartChannelListPropsType = {
    rows: StreamerPointsType[];
    // ! The channels past `rows`, which the server counted but did not list.
    othersCount: number;
    othersPoints: number;
  };

  let { rows, othersCount, othersPoints }: ChartChannelListPropsType = $props();
</script>

{#if rows.length > 0}
  <ul class="flex flex-col gap-1">
    {#each rows as row (row.login)}
      {@const channel = knownChannels[row.login]}
      <li class="flex items-center justify-between gap-4">
        <span class={cn("flex min-w-0 items-center", INLINE_PICTURE_GAP_CLASSES)}>
          <ChannelAvatar
            url={channel?.avatar_url}
            name={channel?.display_name ?? row.login}
            size={AvatarSize.XS}
            live={false}
          />
          <span class="truncate">{channel?.display_name ?? row.login}</span>
        </span>
        <PointsAmount text={number(row.points)} login={row.login} />
      </li>
    {/each}
    {#if othersCount > 0}
      <li class="flex items-center justify-between gap-4 text-muted-foreground">
        <RichText
          text={t.stats_tooltip_other_channels({ channelCount: strong(number(othersCount)) })}
        />
        <PointsAmount text={number(othersPoints)} login={undefined} />
      </li>
    {/if}
  </ul>
{/if}
