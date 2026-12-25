<script lang="ts">
  import { untrack } from "svelte";
  import { SvelteMap } from "svelte/reactivity";
  import { innerWidth } from "svelte/reactivity/window";
  import { Checkbox } from "$lib/components/ui/checkbox";
  import { activeValue } from "../../../lib/accounts/predictions.utils";
  import { streamerView } from "../../../lib/accounts/streamer-view.utils";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import type { ChannelType } from "../../../lib/bindings/ChannelType";
  import type { StreamerSettingsType } from "../../../lib/bindings/StreamerSettingsType";
  import type { ReservedStreamerType } from "../../../lib/accounts/streamer-slots.types";
  import { ensureBanners, knownBanners } from "../../../platform/banners.svelte";
  import { PLATFORM_STREAMER_LIST_NOTES } from "../../../platform/points";
  import { supportChannelOf } from "../../../platform/support";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import IconButton from "../../ui/IconButton.svelte";
  import RichText from "../../ui/RichText.svelte";
  import SearchField from "../../ui/SearchField.svelte";
  import SearchNoResult from "../../ui/SearchNoResult.svelte";
  import SortableList from "../../ui/SortableList.svelte";
  import TextButton from "../../ui/TextButton.svelte";
  import TiledArt from "../../ui/TiledArt.svelte";
  import Toggle from "../../ui/Toggle.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import { IconName } from "../../../lib/icons.constants";
  import { PictureKind } from "../../ui/picture.constants";
  import { ListSize } from "../../ui/virtual-list.constants";
  import BettingStopped from "./BettingStopped.svelte";
  import StreamerRow from "./StreamerRow.svelte";
  import StreamerGoals from "./StreamerGoals.svelte";
  import MilestoneDialog from "./MilestoneDialog.svelte";
  import ConfirmDialog from "../../ui/ConfirmDialog.svelte";
  import type { AccountSettingsType } from "../../../lib/bindings/AccountSettingsType";
  import type { MilestoneType } from "../../../lib/bindings/MilestoneType";
  import {
    milestoneTitle,
    withMilestone,
    withoutMilestone,
  } from "../../../lib/points/milestones.utils";
  import { updateAccountSettings } from "../../../lib/state/account-settings.svelte";
  import { changedWhenSaved, streamerChange } from "../../../lib/state/bulk.svelte";
  import { ChangeKind } from "../../../lib/state/state.constants";
  import { coreLimits } from "../../../lib/state/limits";
  import { number } from "../../../lib/format.utils";
  import { personMarker, strong } from "../../../lib/text.utils";
  import { PRESSED_CLASSES } from "../../ui/ui.constants";
  import { STREAMER_BOX_CLASS } from "../account.constants";

  type StreamerListPropsType = {
    account: AccountSnapshotType;
    channelOf: (login: string) => ChannelType | undefined;
    choosing: boolean;
    selected: string[];
    // ! The channels the search text finds, every one of the list without a text.
    found: StreamerSettingsType[];
    query: string;
    onsearch: (text: string) => void;
    onchoose: () => void;
    onselect: (logins: string[]) => void;
    onreorder: (list: StreamerSettingsType[], moved: StreamerSettingsType) => void;
    ontoggle: (login: string, enabled: boolean) => void;
    onedit: (login: string) => void;
    onremove: (login: string) => void;
    reserved?: ReservedStreamerType | null;
  };

  let {
    account,
    channelOf,
    choosing,
    selected,
    found,
    query,
    onsearch,
    onchoose,
    onselect,
    onreorder,
    ontoggle,
    onedit,
    onremove,
    reserved = null,
  }: StreamerListPropsType = $props();

  const isReserved = (login: string): boolean => reserved !== null && login === reserved.login;

  const streamers = $derived(account.settings.channel_points.streamers);
  const chosen = $derived(new Set(selected));
  const searching = $derived(query.trim() !== "");
  const places = $derived(new Map(streamers.map((s, index) => [s.login, index])));
  const fits = new SvelteMap<string, { fit: boolean; width: number }>();
  const beside = $derived([...fits.values()].every((entry) => entry.fit));

  $effect(() => {
    ensureBanners(streamers.map((s) => s.login));
  });

  const limits = $derived(coreLimits());
  const nameOf = (login: string): string => channelOf(login)?.display_name ?? login;

  // ! A channel's goals live on its row: its target adds one, each goal edits or removes itself.
  let adding = $state<string | null>(null);
  let editing = $state<{ login: string; milestone: MilestoneType } | null>(null);
  let removing = $state<{ login: string; milestone: MilestoneType } | null>(null);

  const changeGoals = (
    login: string,
    apply: (milestones: MilestoneType[]) => MilestoneType[],
  ): void => {
    const edit = (settings: AccountSettingsType): void => {
      const streamer = settings.channel_points.streamers.find((item) => item.login === login);

      if (streamer) {
        streamer.milestones = apply(streamer.milestones);
      }
    };

    void changedWhenSaved(
      updateAccountSettings(account.id, edit),
      account.id,
      streamerChange(ChangeKind.STREAMER_GOALS, {
        avatar: channelOf(login)?.avatar_url,
        name: nameOf(login),
        channel: login,
      }),
      edit,
    );
  };

  const saveGoal = (
    login: string,
    milestone: MilestoneType,
    replacing: MilestoneType | null,
  ): void => {
    adding = null;
    editing = null;
    changeGoals(login, (milestones) => withMilestone(milestones, milestone, replacing));
  };

  const tick = (login: string, checked: boolean): void =>
    onselect(checked ? [...selected, login] : selected.filter((item) => item !== login));

  // ! Only the rows near the view are drawn: a row scrolled away keeps its last word while the
  // window keeps its width, so the placement never flips back and forth with the scroll; another
  // width forgets the words of the rows not drawn, a channel removed loses its own.
  const measure = (login: string, fit: boolean): void => {
    untrack(() => {
      const width = innerWidth.current ?? 0;

      for (const [other, entry] of fits) {
        if (entry.width !== width) {
          fits.delete(other);
        }
      }

      const known = fits.get(login);

      if (known?.fit !== fit || known.width !== width) {
        fits.set(login, { fit, width });
      }
    });
  };

  $effect(() => {
    const kept = new Set(streamers.map((s) => s.login));

    for (const login of fits.keys()) {
      if (!kept.has(login)) {
        fits.delete(login);
      }
    }
  });
</script>

<SortableList
  items={found}
  filter={searching
    ? {
        placeOf: (streamer: StreamerSettingsType) => places.get(streamer.login) ?? 0,
        total: streamers.length,
        reason: t.channel_points_search_locked(),
        empty: noResult,
      }
    : null}
  key={(streamer) => streamer.login}
  name={(streamer) => nameOf(streamer.login)}
  empty={t.account_points_empty()}
  upLabel={t.common_up()}
  downLabel={t.common_down()}
  size={ListSize.WHOLE}
  ranked={true}
  {onreorder}
  note={reserved
    ? {
        holds: (streamer: StreamerSettingsType, place: number) =>
          isReserved(streamer.login) &&
          streamer.enabled &&
          place > 0 &&
          place === streamers.length - 1,
        label: reservedLabel,
      }
    : undefined}
  header={listHeader}
>
  {#snippet lead(s)}
    {#if choosing}
      <Checkbox
        class={STREAMER_BOX_CLASS}
        checked={chosen.has(s.login)}
        aria-label={channelOf(s.login)?.display_name ?? s.login}
        onCheckedChange={(checked) => tick(s.login, checked === true)}
      />
    {/if}
  {/snippet}
  {#snippet background(s)}
    {@const banner = knownBanners[s.login]}
    {@const picture = channelOf(s.login)?.avatar_url}
    {#if s.login === supportChannelOf(account)}
      <!-- ! The support channel's own surface, the premium's gold to its lavender, never its tiled
           picture: the row is the premium its points earn. -->
      <span
        class="absolute inset-0 -z-10 border-y border-premium-to/30 bg-linear-to-b from-premium-to/10 to-premium-from/15"
        aria-hidden="true"
        data-support-surface
      ></span>
    {:else if banner}
      <span
        class={[
          "absolute inset-0 -z-10 bg-cover bg-center opacity-20 [mask-image:linear-gradient(to_right,black,transparent_75%)] dark:opacity-30",
          !s.enabled && "grayscale",
        ]}
        style:background-image="url({banner})"
        aria-hidden="true"
        data-picture-layer
      ></span>
    {:else if picture}
      <TiledArt url={picture} kind={PictureKind.CHANNEL} grey={!s.enabled} />
    {/if}
  {/snippet}
  {#snippet row(s)}
    {@const view = streamerView(account, s.login)}
    {@const limit = activeValue(s.predictions, "loss_limit")}
    <div class="flex min-w-0 flex-1 flex-col gap-1.5">
      <StreamerRow
        {account}
        streamer={s}
        channel={channelOf(s.login)}
        {view}
        {beside}
        onmeasure={measure}
      />
      <!-- ! A goal reads the same points or streak data for every channel, DropsAlerts included:
           the reserved slot only keeps its own place and its own removal, never its goals. -->
      <StreamerGoals
        streamer={s}
        {view}
        onedit={(milestone) => (editing = { login: s.login, milestone })}
        onremove={(milestone) => (removing = { login: s.login, milestone })}
      />
      {#if view?.bet_loss?.stopped_at && s.predictions.enabled && limit !== null}
        <BettingStopped accountId={account.id} login={s.login} lost={view.bet_loss.lost} {limit} />
      {/if}
    </div>
  {/snippet}
  {#snippet actions(s)}
    <Toggle
      checked={s.enabled}
      disabled={false}
      label={t.common_enabled()}
      onchange={(enabled) => ontoggle(s.login, enabled)}
    />
    {@const set = s.milestones.length > 0}
    <IconButton
      icon={IconName.TARGET}
      label={t.farm_goal_add({ channel: nameOf(s.login) })}
      pressed={set}
      class={set ? PRESSED_CLASSES : undefined}
      busy={false}
      disabled={s.milestones.length >= limits.milestones_max}
      variant={ButtonVariant.GHOST}
      size={ButtonSize.SM}
      onclick={() => (adding = s.login)}
    />
    <IconButton
      icon={IconName.EDIT}
      label={t.common_edit()}
      busy={false}
      disabled={false}
      variant={ButtonVariant.GHOST}
      size={ButtonSize.SM}
      onclick={() => onedit(s.login)}
    />
    <IconButton
      icon={IconName.TRASH}
      label={t.confirm_remove()}
      busy={false}
      disabled={false}
      reason={reserved && isReserved(s.login) ? reserved.keep : undefined}
      variant={ButtonVariant.DANGER_GHOST}
      size={ButtonSize.SM}
      onclick={() => onremove(s.login)}
    />
  {/snippet}
</SortableList>

<MilestoneDialog
  open={adding !== null || editing !== null}
  {streamers}
  {channelOf}
  {editing}
  preset={adding}
  onsave={saveGoal}
  onclose={() => {
    adding = null;
    editing = null;
  }}
/>

<ConfirmDialog
  open={removing !== null}
  title={t.confirm_remove_milestone_title()}
  text={removing
    ? t.confirm_remove_milestone_text({
        streamer: personMarker(0),
        milestone: milestoneTitle(removing.milestone, removing.login),
      })
    : ""}
  people={removing
    ? [
        {
          name: nameOf(removing.login),
          avatar: channelOf(removing.login)?.avatar_url,
          channel: removing.login,
        },
      ]
    : []}
  confirmLabel={t.confirm_remove()}
  busyLabel={t.confirm_removing()}
  confirmIcon={IconName.TRASH}
  confirmVariant={ButtonVariant.DANGER}
  busy={false}
  onconfirm={() => {
    if (removing) {
      const { login, milestone } = removing;

      changeGoals(login, (milestones) => withoutMilestone(milestones, milestone));
    }

    removing = null;
  }}
  oncancel={() => (removing = null)}
/>

{#snippet noResult()}
  <div class="px-3 py-6 text-center"><SearchNoResult shown={true} {query} /></div>
{/snippet}

{#snippet listHeader()}
  <span class="flex min-w-0 flex-1 items-center gap-3 max-sm:basis-full" data-channel-search>
    <span class="w-full max-w-64 max-sm:max-w-none">
      <SearchField
        bind:value={() => query, onsearch}
        busy={false}
        placeholder={t.channel_points_search()}
        aria-label={t.channel_points_search()}
      />
    </span>
    {#if searching && found.length > 0}
      <span class="shrink-0 text-hint text-muted-foreground" role="status">
        <RichText
          text={t.channel_points_search_found({
            found: strong(number(found.length)),
            total: strong(number(streamers.length)),
          })}
        />
      </span>
    {/if}
  </span>
  <span class="ml-auto flex flex-wrap items-center justify-end gap-x-3 gap-y-2">
    {#each PLATFORM_STREAMER_LIST_NOTES as Note, index (index)}<Note {account} />{/each}
    {#if !choosing}
      <TextButton
        label={t.selection_start()}
        icon={IconName.EDIT}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.SM}
        type={ButtonType.BUTTON}
        disabled={false}
        onclick={onchoose}
      />
    {/if}
  </span>
{/snippet}

{#snippet reservedLabel()}
  {#if reserved}
    <p class="px-3 py-2 text-muted-foreground"><RichText text={reserved.hint} /></p>
  {/if}
{/snippet}
