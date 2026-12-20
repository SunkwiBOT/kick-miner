<script lang="ts">
  import { TableCell, TableRow } from "$lib/components/ui/table";
  import { cn } from "$lib/utils";
  import { INLINE_PICTURE_GAP_CLASSES } from "./ui/ui.constants";
  import type { MinerEventType } from "../lib/bindings/MinerEventType";
  import { historyView } from "../lib/events/detail.utils";
  import { eventNamesAccount } from "../lib/events/event-text.utils";
  import { EVENT_ICONS, EVENT_MEANINGS } from "../lib/events/events.constants";
  import { eventIcon } from "../lib/events/events.utils";
  import { EVENT_KIND_LABELS } from "../lib/events/labels.utils";
  import CategoryName from "./ui/CategoryName.svelte";
  import ChannelLink from "./ui/ChannelLink.svelte";
  import { app } from "../lib/state/app.svelte";
  import { t } from "../lib/i18n/i18n.svelte";
  import { nameText, personMarker, type TextPersonType } from "../lib/text.utils";
  import { formatClock, formatDate, formatShortDateTime } from "../lib/time/time.utils";
  import Avatar from "./ui/Avatar.svelte";
  import Badge from "./ui/Badge.svelte";
  import EmptyValue from "./ui/EmptyValue.svelte";
  import MiningBadge from "./ui/MiningBadge.svelte";
  import RewardImage from "./ui/RewardImage.svelte";
  import Part from "./ui/Part.svelte";
  import Parts from "./ui/Parts.svelte";
  import RichText from "./ui/RichText.svelte";
  import Thumb from "./ui/Thumb.svelte";
  import Tip from "./ui/Tip.svelte";
  import Value from "./ui/Value.svelte";
  import { AvatarSize, PictureKind, THUMB_PIXELS, ThumbSize } from "./ui/picture.constants";

  type HistoryEventPropsType = {
    event: MinerEventType;
    showAccount: boolean;
    wide: boolean;
  };

  let { event, showAccount, wide }: HistoryEventPropsType = $props();

  const { owner, login, accountName, miner, sentence, reward, detail, picture, game } = $derived(
    historyView(event, app.snapshot?.accounts ?? []),
  );

  // ! A card names who and where in one phrase (« account at channel »): each language orders the two.
  const where = $derived.by((): { text: string; people: TextPersonType[] } | null => {
    const account: TextPersonType | null =
      showAccount && event.account_id && !eventNamesAccount(event)
        ? { name: accountName, avatar: owner?.avatar_url, channel: null }
        : null;
    const channel: TextPersonType | null = login
      ? { name: event.context.channel_name ?? login, avatar: event.context.avatar, channel: login }
      : null;

    if (account && channel) {
      return {
        text: t.journal_account_at_channel({ account: personMarker(0), channel: personMarker(1) }),
        people: [account, channel],
      };
    }

    const alone = account ?? channel;

    return alone ? { text: personMarker(0), people: [alone] } : null;
  });
</script>

<!-- ! A square column, so a narrower box art keeps the sentences beside it aligned. -->
{#snippet eventPicture()}
  <span
    class="flex shrink-0 justify-center"
    style:width="{THUMB_PIXELS[ThumbSize.SM]}px"
    data-event-picture
  >
    {#if reward}
      <RewardImage url={reward.url} color={reward.color} size={THUMB_PIXELS[ThumbSize.SM]} />
    {:else}<Thumb
        src={picture?.src}
        kind={picture?.kind ?? PictureKind.TILE}
        size={ThumbSize.SM}
        fallback={{ icon: eventIcon(event) }}
      />{/if}
  </span>
{/snippet}

{#snippet gameName(size: ThumbSize)}
  {#if game}<CategoryName name={game.name} url={game.url} art={game.art} {size} />{/if}
{/snippet}

{#snippet sentenceText()}
  <span class="leading-snug break-words">
    <RichText {...sentence} />
  </span>
{/snippet}

{#snippet channelLink(channel: string, size: AvatarSize)}
  {@const channelName = event.context.channel_name ?? channel}
  <ChannelLink login={channel} name={channelName} avatar={event.context.avatar} {size} />
{/snippet}

{#snippet kindBadge()}
  <Badge
    text={EVENT_KIND_LABELS[event.kind]()}
    meaning={EVENT_MEANINGS[event.kind]}
    icon={EVENT_ICONS[event.kind]}
  />
{/snippet}

{#snippet minerBadge()}
  {#if miner}<MiningBadge kind={miner} />{/if}
{/snippet}

{#if wide}
  <TableRow>
    <!-- ! The date over its time: the narrowest column the table can keep. -->
    <TableCell class="pl-0 text-xs text-muted-foreground tabular-nums">
      <time datetime={event.at} class="flex flex-col">
        <Value text={formatDate(event.at, true)} />
        <Value text={formatClock(event.at)} />
      </time>
    </TableCell>
    {#if showAccount}
      <TableCell>
        {#if event.account_id}
          <Tip text={nameText(accountName)} whenCut={true}>
            {#snippet children(props)}
              <span
                {...props}
                tabindex="-1"
                class={cn(
                  "inline-flex min-w-max items-center whitespace-nowrap",
                  INLINE_PICTURE_GAP_CLASSES,
                )}
              >
                <Avatar url={owner?.avatar_url} name={accountName} size={AvatarSize.XS} />
                <span class="truncate font-semibold">{accountName}</span>
              </span>
            {/snippet}
          </Tip>
        {:else}
          <EmptyValue />
        {/if}
      </TableCell>
    {/if}
    <TableCell class="max-w-0 whitespace-normal">
      <span class="flex items-center gap-2.5">
        {@render eventPicture()}
        <Tip {...sentence} whenCut={true}>
          {#snippet children(props)}
            <span {...props} tabindex="-1" class="flex min-w-0 flex-col">
              <span class="line-clamp-2">{@render sentenceText()}</span>
              {#if detail.length > 0}<Parts class="text-xs text-muted-foreground">
                  {#each detail as part, index (index)}<Part>
                      <span class="truncate"><RichText text={part} /></span>
                    </Part>{/each}
                </Parts>{/if}
            </span>
          {/snippet}
        </Tip>
      </span>
    </TableCell>
    <TableCell>
      {#if login}
        <Tip text={nameText(event.context.channel_name ?? login)} whenCut={true}>
          {#snippet children(props)}
            <span {...props} tabindex="-1" class="inline-flex min-w-max whitespace-nowrap">
              {@render channelLink(login, AvatarSize.MD)}
            </span>
          {/snippet}
        </Tip>
      {:else}
        <EmptyValue />
      {/if}
    </TableCell>
    <TableCell>
      {#if game}<Tip text={nameText(game.name)} whenCut={true}>
          {#snippet children(props)}
            <span
              {...props}
              tabindex="-1"
              class="inline-flex min-w-max whitespace-nowrap"
              data-event-game
            >
              {@render gameName(ThumbSize.SM)}
            </span>
          {/snippet}
        </Tip>{:else}<EmptyValue />{/if}
    </TableCell>
    <TableCell>{@render kindBadge()}</TableCell>
    <TableCell>
      {#if miner}{@render minerBadge()}{:else}<EmptyValue />{/if}
    </TableCell>
  </TableRow>
{:else}
  <li class="flex gap-2.5 py-3">
    {@render eventPicture()}
    <div class="flex min-w-0 flex-1 flex-col gap-1">
      {@render sentenceText()}
      {#if detail.length > 0}<Parts class="text-xs break-words text-muted-foreground">
          {#each detail as part, index (index)}<Part><RichText text={part} /></Part>{/each}
        </Parts>{/if}
      <!-- ! « date · account at channel · game », wrapping between words. -->
      <Parts class="text-xs leading-relaxed text-muted-foreground">
        <Part class="tabular-nums">
          <Value text={formatShortDateTime(event.at)} />
        </Part>{#if where}<Part>
            <span data-event-where>
              <RichText text={where.text} people={where.people} />
            </span>
          </Part>{/if}{#if game}<Part>
            <span class="inline-flex max-w-full" data-event-game>
              {@render gameName(ThumbSize.XS)}
            </span>
          </Part>{/if}
      </Parts>
      <span class="flex flex-wrap items-center gap-1.5">
        {@render kindBadge()}
        {@render minerBadge()}
      </span>
    </div>
  </li>
{/if}
