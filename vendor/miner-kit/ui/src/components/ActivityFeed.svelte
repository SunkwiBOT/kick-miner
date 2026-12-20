<script lang="ts">
  import EmptyState from "./ui/EmptyState.svelte";
  import { EventKind } from "../lib/bindings/EventKind";
  import type { MinerEventType } from "../lib/bindings/MinerEventType";
  import { eventDetail } from "../lib/events/detail.utils";
  import { eventRewardPicture, redeemedReward } from "../platform/events";
  import { EVENT_ICONS, EVENT_MEANINGS } from "../lib/events/events.constants";
  import { EVENT_KIND_LABELS } from "../lib/events/labels.utils";
  import { eventIcon } from "../lib/events/events.utils";
  import { eventNamesAccount, eventText } from "../lib/events/event-text.utils";
  import { ensureChannels } from "../lib/channels/channels.svelte";
  import { shownEvent, unnamedChannels } from "../lib/events/shown.svelte";
  import { app } from "../lib/state/app.svelte";
  import { formatClock, formatShortDateTime } from "../lib/time/time.utils";
  import { cn } from "$lib/utils";
  import { INLINE_PICTURE_GAP_CLASSES } from "./ui/ui.constants";
  import Avatar from "./ui/Avatar.svelte";
  import Part from "./ui/Part.svelte";
  import Parts from "./ui/Parts.svelte";
  import Badge from "./ui/Badge.svelte";
  import ChannelAvatar from "./ui/ChannelAvatar.svelte";
  import RewardImage from "./ui/RewardImage.svelte";
  import RichText from "./ui/RichText.svelte";
  import Thumb from "./ui/Thumb.svelte";
  import Value from "./ui/Value.svelte";
  import CategoryName from "./ui/CategoryName.svelte";
  import { eventCampaignArt, eventGame } from "../lib/catalogue/campaign-picture.utils";
  import { AvatarSize, PictureKind, THUMB_PIXELS, ThumbSize } from "./ui/picture.constants";

  type ActivityFeedPropsType = {
    events: MinerEventType[];
    showAccount: boolean;
    wide: boolean;
    empty: string;
  };

  type PictureType = {
    src: string | null | undefined;
    kind: PictureKind;
    channel?: string;
  };

  let { events, showAccount, wide, empty }: ActivityFeedPropsType = $props();

  const shown = $derived(events.map(shownEvent));

  $effect(() => {
    ensureChannels(unnamedChannels(events));
  });

  const accountOf = (id: string) => app.snapshot?.accounts.find((a) => a.id === id);

  const picture = (event: MinerEventType): PictureType => {
    const { avatar } = event.context;
    const reward = eventRewardPicture(event);

    if (reward) {
      return { src: reward, kind: PictureKind.TILE };
    }

    const about =
      event.kind === EventKind.DROP_PROGRESS ||
      event.kind === EventKind.CAMPAIGN_FINISHED ||
      event.kind === EventKind.CAMPAIGN_SET_ASIDE ||
      event.kind === EventKind.CAMPAIGN_RETRIED ||
      event.kind === EventKind.DROP_UNLINKED ||
      event.kind === EventKind.CAMPAIGN_UNLINKED;
    const campaign = eventCampaignArt(event);

    if (campaign && about) {
      return campaign;
    }

    if (avatar) {
      return { src: avatar, kind: PictureKind.CHANNEL, channel: event.context.channel };
    }

    if (campaign) {
      return campaign;
    }

    if (!event.account_id) {
      return { src: null, kind: PictureKind.TILE };
    }

    return { src: accountOf(event.account_id)?.avatar_url, kind: PictureKind.PERSON };
  };
</script>

{#if events.length === 0}
  <EmptyState text={empty} />
{:else}
  <!-- ! Wide, the game of an event about a campaign and the kind's badge have columns shared by
  every row (a subgrid), the badge's as wide as the longest one so it is never cut; narrower, they
  go under the sentence instead of squeezing it into breaking inside its words. -->
  <div class="@container">
    <ul
      class={cn(
        "m-0 flex list-none flex-col p-0 @4xl:grid @4xl:gap-x-3",
        wide
          ? "@4xl:grid-cols-[7.5rem_2.25rem_minmax(0,1fr)_11rem_auto]"
          : "@4xl:grid-cols-[3rem_2.25rem_minmax(0,1fr)_11rem_auto]",
      )}
    >
      {#each shown as e (e.id + e.at + e.title)}
        {@const p = picture(e)}
        {@const reward = redeemedReward(e)}
        {@const acc = accountOf(e.account_id)}
        {@const sentence = eventText(e, { channelShown: false, linked: true, gameShown: true })}
        {@const detail = eventDetail(e)}
        {@const accountShown = showAccount && !!e.account_id && !eventNamesAccount(e)}
        {@const game = eventGame(e)}
        {@const side = cn(game ? "row-span-3" : "row-span-2", "@4xl:row-span-1")}
        <li
          class={cn(
            "grid items-center gap-x-3 gap-y-1 border-b py-2.5 last:border-b-0",
            wide
              ? "grid-cols-[7.5rem_2.25rem_minmax(0,1fr)]"
              : "grid-cols-[3rem_2.25rem_minmax(0,1fr)]",
            "@4xl:col-span-5 @4xl:grid-cols-subgrid",
          )}
        >
          <span class={cn("text-xs text-muted-foreground tabular-nums", side)}>
            <Value text={wide ? formatShortDateTime(e.at) : formatClock(e.at)} />
          </span>
          {#if reward}
            <span class={cn("flex justify-center", side)} data-event-picture>
              <RewardImage
                url={reward.url}
                color={reward.color}
                size={THUMB_PIXELS[ThumbSize.MD]}
              />
            </span>
          {:else if p.channel}
            <span class={cn("flex justify-center", side)} data-event-picture>
              <ChannelAvatar
                url={p.src}
                name={e.context.channel_name ?? p.channel}
                size={AvatarSize.MD}
                live={false}
              />
            </span>
          {:else}
            <span class={cn("flex justify-center", side)} data-event-picture>
              <Thumb
                src={p.src}
                kind={p.kind}
                size={ThumbSize.MD}
                fallback={{ icon: eventIcon(e) }}
              />
            </span>
          {/if}
          <span class="col-start-3 row-start-1 flex min-w-0 flex-col gap-0.5">
            <span class="text-sm leading-snug break-words">
              <RichText {...sentence} />
            </span>
            {#if accountShown || detail.length > 0}
              <Parts class="text-xs text-muted-foreground">
                {#if accountShown}
                  <Part class={cn("items-center", INLINE_PICTURE_GAP_CLASSES)}>
                    <Avatar
                      url={acc?.avatar_url}
                      name={acc?.display_name ?? e.account_login}
                      size={AvatarSize.XS}
                    />
                    <span class="font-semibold text-foreground/80">
                      {acc?.display_name ?? e.account_login}
                    </span>
                  </Part>
                {/if}
                {#each detail as part, index (index)}<Part>
                    <span class="truncate"><RichText text={part} /></span>
                  </Part>{/each}
              </Parts>
            {/if}
          </span>
          {#if game}<span
              class="col-start-3 row-start-2 flex min-w-0 text-sm @4xl:col-start-4 @4xl:row-start-1"
              data-event-game
            >
              <CategoryName name={game.name} url={game.url} art={game.art} size={ThumbSize.SM} />
            </span>{/if}
          <span
            class={cn(
              "col-start-3 flex justify-start @4xl:col-start-5 @4xl:row-start-1 @4xl:justify-end",
              game ? "row-start-3" : "row-start-2",
            )}
            data-event-kind
          >
            <Badge
              text={EVENT_KIND_LABELS[e.kind]()}
              meaning={EVENT_MEANINGS[e.kind]}
              icon={EVENT_ICONS[e.kind]}
              wraps={true}
            />
          </span>
        </li>
      {/each}
    </ul>
  </div>
{/if}
