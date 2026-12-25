<script lang="ts">
  import { untrack } from "svelte";
  import { takeAddChannelRequest } from "../../lib/points/add-channel.svelte";
  import ConfirmDialog from "../ui/ConfirmDialog.svelte";
  import type { StreamerOption } from "../../lib/accounts/accounts.constants";
  import { placeOf } from "../../lib/accounts/changes.utils";
  import { setFarmSwitch, turnOnAlone } from "../../lib/accounts/farm-edits";
  import { POINTS_SWITCH, openPointsMaster } from "../../lib/accounts/farm-switches";
  import { maxWatchedChannelsParams } from "../../lib/accounts/slots.utils";
  import { viewingSummary } from "../../lib/points/viewing-order";
  import {
    moveStreamer,
    removeStreamers,
    setStreamerEnabled,
    setStreamersOptions,
  } from "../../lib/accounts/points.utils";
  import type { AccountSettingsType } from "../../lib/bindings/AccountSettingsType";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { ChannelType } from "../../lib/bindings/ChannelType";
  import type { StreamerSettingsType } from "../../lib/bindings/StreamerSettingsType";
  import { ImportSource } from "../../lib/accounts/accounts.constants";
  import { accountChannel, ensureChannels } from "../../lib/channels/channels.svelte";
  import { number } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { matchesSearch, normalizeSearch } from "../../lib/search/search.utils";
  import { openSearch, openTab, showSearch, showTab } from "../../lib/state/router";
  import {
    ACCOUNT_POINTS_TAB_PARAM,
    AccountPointsTab,
    AccountSettingsSection,
  } from "../../lib/state/routes.constants";
  import { openSettingsSection } from "../../lib/state/section-spy.svelte";
  import { linkMarker, personMarker, strong, type TextPersonType } from "../../lib/text.utils";
  import {
    type ChangeToastType,
    changedWhenSaved,
    streamerChange,
    streamerMoved,
    streamersCounted,
  } from "../../lib/state/bulk.svelte";
  import { ChangeKind, PAGE_ICONS, Page } from "../../lib/state/state.constants";
  import { updateAccountSettings } from "../../lib/state/account-settings.svelte";
  import FeatureOff from "../ui/FeatureOff.svelte";
  import OrderLine from "../ui/OrderLine.svelte";
  import PageBody from "../ui/PageBody.svelte";
  import Panel from "../ui/Panel.svelte";
  import RichText from "../ui/RichText.svelte";
  import Segmented from "../ui/Segmented.svelte";
  import SelectionBar from "../ui/SelectionBar.svelte";
  import { liveSelection } from "../ui/selection.utils";
  import Setting from "../ui/Setting.svelte";
  import SwitchedPart from "../ui/SwitchedPart.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { IconName } from "../../lib/icons.constants";
  import FollowSync from "./points/FollowSync.svelte";
  import GroupEditDialog from "./points/GroupEditDialog.svelte";
  import ImportDialog from "./points/ImportDialog.svelte";
  import ExclusionModules from "./exclusions/ExclusionModules.svelte";
  import StreamerList from "./points/StreamerList.svelte";
  import ViewingOrder from "./points/ViewingOrder.svelte";
  import { CHANNEL_POINTS_PAGE_SIDES } from "../../platform/exclusions";
  import {
    PLATFORM_POINTS_BANNERS,
    PLATFORM_SUPPORT_SLOT,
    supportChannelOf,
    supportOffer,
  } from "../../platform/support";
  import FirstSteps from "../ui/FirstSteps.svelte";
  import SupportOfferButtons from "../SupportOfferButtons.svelte";
  import type { ReservedStreamerType } from "../../lib/accounts/streamer-slots.types";
  import StreamerDialog from "./StreamerDialog.svelte";

  type AccountPointsPropsType = { account: AccountSnapshotType };

  let { account }: AccountPointsPropsType = $props();

  const streamers = $derived(account.settings.channel_points.streamers);
  const supportLogin = $derived(supportChannelOf(account));
  // ! No channel watched for its points yet (none listed, or only the app's support channel off):
  // the page offers what to do first instead of an empty list.
  const nothingWatched = $derived(streamers.every((s) => s.login === supportLogin && !s.enabled));
  const offer = $derived(supportOffer?.(account) ?? null);
  const pointsOn = $derived(POINTS_SWITCH.on(account.settings));
  // ! A channel removed by hand never comes back by itself: its confirmation says so.
  const syncOn = $derived(account.settings.channel_points.follow_sync.enabled);
  // ! Not a tab: it opens the account's settings at their channel points section, on a click only.
  const SETTINGS = "settings";
  const TABS: AccountPointsTab[] = Object.values(AccountPointsTab);

  const tab = $derived(openTab(ACCOUNT_POINTS_TAB_PARAM, TABS, AccountPointsTab.STREAMERS));
  const exclusions = $derived(account.settings.exclusions);
  const excludedCount = $derived(
    [...exclusions.ignored, ...exclusions.categories, ...exclusions.words].filter(
      (entry) => entry.sides.channel_points,
    ).length,
  );

  const choose = (next: string): void => {
    const shown = TABS.find((value) => value === next);

    if (next === SETTINGS) {
      openSettingsSection(Page.ACCOUNT_SETTINGS, AccountSettingsSection.POINTS, account.id);
    } else if (shown) {
      showTab(ACCOUNT_POINTS_TAB_PARAM, shown);
    }
  };

  const channelOf = (login: string): ChannelType | undefined => accountChannel(account, login);

  $effect(() => {
    ensureChannels(streamers.map((s) => s.login).filter((login) => !channelOf(login)));
  });

  const subjectOf = (login: string): TextPersonType => {
    const channel = channelOf(login);

    return { avatar: channel?.avatar_url, name: channel?.display_name ?? login, channel: login };
  };

  const saveChange = (
    said: ChangeToastType,
    apply: (settings: AccountSettingsType) => void,
  ): void => {
    void changedWhenSaved(updateAccountSettings(account.id, apply), account.id, said, apply);
  };

  // ! Asked once, on arrival: the page then keeps its own dialog state.
  let adding = $state(untrack(() => takeAddChannelRequest(account.id)));
  let editing = $state<string | null>(null);
  let importing = $state(false);

  const members = $derived(
    streamers
      .map((s) => s.login)
      .sort()
      .join("\n"),
  );

  let picked = $state<{ members: string; logins: string[] }>({ members: "", logins: [] });
  const selected = $derived(picked.members === members ? picked.logins : []);

  const select = (logins: string[]): void => {
    picked = { members, logins };
  };

  // ! The « select / edit » mode, as the Home's: the boxes show only in it, for this account only.
  let choosingFor = $state<string | null>(null);
  const choosing = $derived(choosingFor === account.id);

  const stopChoosing = (): void => {
    choosingFor = null;
    select([]);
  };

  const query = $derived(openSearch());
  const found = $derived.by((): StreamerSettingsType[] => {
    const needle = normalizeSearch(query);

    return needle
      ? streamers.filter(({ login }) =>
          [login, channelOf(login)?.display_name ?? ""].some((name) => matchesSearch(name, needle)),
        )
      : streamers;
  });
  const foundLogins = $derived(new Set(found.map(({ login }) => login)));

  // ! « Select all » acts on what the search finds: the channels ticked outside it stay so.
  const selectFound = (all: boolean): void => {
    const others = selected.filter((login) => !foundLogins.has(login));

    select(all ? [...others, ...foundLogins] : others);
  };

  let grouping = $state(false);
  let removingSelected = $state(false);

  // ! The app's support channel keeps its place: ticked with others, the others go alone.
  const removable = $derived(
    selected.filter((login) => reserved === null || login !== reserved.login),
  );

  const removeSelected = (): void => {
    const logins = new Set(removable);

    removingSelected = false;
    select([]);
    saveChange(streamersCounted(ChangeKind.STREAMERS_REMOVED, logins.size), (settings) =>
      removeStreamers(settings, logins),
    );
  };

  const saveGroup = (values: StreamerSettingsType, changes: StreamerOption[]): void => {
    const logins = new Set(selected);

    grouping = false;
    select([]);

    if (changes.length === 0) {
      return;
    }

    saveChange(streamersCounted(ChangeKind.STREAMERS_EDITED, logins.size), (settings) =>
      setStreamersOptions(settings, logins, values, changes),
    );
  };

  const setEnabled = (login: string, enabled: boolean): void => {
    saveChange(
      streamerChange(
        enabled ? ChangeKind.STREAMER_ENABLED : ChangeKind.STREAMER_DISABLED,
        subjectOf(login),
      ),
      (settings) => setStreamerEnabled(settings, login, enabled),
    );
  };

  let removing = $state<string | null>(null);
  const removingChannel = $derived(removing ? channelOf(removing) : undefined);

  const remove = (login: string): void => {
    saveChange(streamerChange(ChangeKind.STREAMER_REMOVED, subjectOf(login)), (settings) =>
      removeStreamers(settings, new Set([login])),
    );
  };

  // ! Any channel moves past the app's support channel: last of the list, it is out of it (a line
  // says so above it); anywhere else, it ranks as any other channel.
  const reorder = (list: StreamerSettingsType[], moved: StreamerSettingsType): void => {
    const place = placeOf(
      list.map((item) => item.login),
      moved.login,
    );

    saveChange(streamerMoved(subjectOf(moved.login), place.index), (settings) =>
      moveStreamer(settings, moved.login, place),
    );
  };

  const reserved = $derived.by((): ReservedStreamerType | null => {
    const login = supportLogin;

    if (login === null || PLATFORM_SUPPORT_SLOT === null) {
      return null;
    }

    return {
      login,
      hint: PLATFORM_SUPPORT_SLOT.hint(account.settings.channel_points.follows.enabled),
      keep: PLATFORM_SUPPORT_SLOT.keep(),
    };
  });
</script>

<PageBody>
  {#each PLATFORM_POINTS_BANNERS as Banner, index (index)}<Banner
      {account}
      besideChannels={tab === AccountPointsTab.STREAMERS}
      onchannels={() => showTab(ACCOUNT_POINTS_TAB_PARAM, AccountPointsTab.STREAMERS)}
    />{/each}
  <!-- ! The tabs scroll in their own strip: a closed banner's « ? » stays on their line. -->
  <div class="flex items-center gap-3">
    <Segmented
      value={tab}
      label={t.channel_points_tabs_label()}
      onchange={choose}
      options={[
        {
          value: AccountPointsTab.STREAMERS,
          label: t.account_points_streamers(),
          icon: IconName.USERS,
          count: streamers.length,
        },
        { value: AccountPointsTab.RULES, label: t.order_tab(), icon: IconName.LIST_ORDERED },
        {
          value: AccountPointsTab.EXCLUSIONS,
          label: t.drops_tab_exclusions(),
          icon: IconName.EYE_OFF,
          count: excludedCount,
        },
        { value: SETTINGS, label: t.drops_tab_settings(), icon: IconName.SETTINGS },
      ]}
    />
    {#each PLATFORM_POINTS_BANNERS as Banner, index (index)}<Banner
        {account}
        besideChannels={tab === AccountPointsTab.STREAMERS}
        onchannels={() => showTab(ACCOUNT_POINTS_TAB_PARAM, AccountPointsTab.STREAMERS)}
        help
      />{/each}
  </div>

  {#if tab === AccountPointsTab.EXCLUSIONS}
    <ExclusionModules {account} focus={CHANNEL_POINTS_PAGE_SIDES} />
  {:else if tab === AccountPointsTab.RULES}
    {#if pointsOn}
      <div class="max-w-4xl">
        <ViewingOrder {account} {channelOf} {supportLogin} ontoggle={setEnabled} />
      </div>
    {:else}
      {@render pointsOffMessage()}
    {/if}
  {:else}
    <!-- ! The page's master switch, above everything it rules, like the Drops page's. -->
    <div class="rounded-lg border px-3" data-points-master>
      <Setting
        title={POINTS_SWITCH.label()}
        description={POINTS_SWITCH.hint()}
        checked={pointsOn}
        disabled={false}
        onchange={(on) => void setFarmSwitch(account, POINTS_SWITCH, on)}
      />
      <SwitchedPart on={pointsOn}><FollowSync {account} /></SwitchedPart>
    </div>
    {#if !pointsOn}
      {@render pointsOffMessage()}
    {:else if nothingWatched}
      <FirstSteps
        title={t.points_first_title()}
        text={t.points_first_text()}
        steps={[
          {
            icon: IconName.PLUS,
            title: t.channel_points_add_title(),
            text: t.points_first_add(),
            action: addStep,
          },
          {
            icon: IconName.IMPORT,
            title: t.import_title(),
            text: t.points_first_import(),
            action: importStep,
          },
          ...(offer
            ? [
                {
                  icon: IconName.STAR,
                  title: offer.title(),
                  text: offer.hint(),
                  action: supportStep,
                },
              ]
            : []),
        ]}
      />
    {:else}
      <OrderLine
        title={t.channel_points_order_title()}
        summary={viewingSummary(account.settings)}
        onopen={() => showTab(ACCOUNT_POINTS_TAB_PARAM, AccountPointsTab.RULES)}
      />
      <Panel
        title={t.account_points_streamers()}
        count={streamers.length}
        description={t.account_points_streamers_hint(maxWatchedChannelsParams())}
      >
        {#snippet actions()}
          <TextButton
            label={t.channel_points_import()}
            icon={IconName.IMPORT}
            variant={ButtonVariant.OUTLINE}
            size={ButtonSize.SM}
            type={ButtonType.BUTTON}
            disabled={false}
            onclick={() => (importing = true)}
          />
          <TextButton
            label={t.channel_points_add_title()}
            icon={IconName.PLUS}
            variant={ButtonVariant.PRIMARY}
            size={ButtonSize.SM}
            type={ButtonType.BUTTON}
            disabled={false}
            onclick={() => (adding = true)}
          />
        {/snippet}
        <div data-channel-list>
          <StreamerList
            {account}
            {channelOf}
            {choosing}
            {selected}
            {found}
            {query}
            onsearch={showSearch}
            onchoose={() => (choosingFor = account.id)}
            onselect={select}
            onreorder={reorder}
            ontoggle={setEnabled}
            onedit={(login) => (editing = login)}
            onremove={(login) => (removing = login)}
            {reserved}
          />
        </div>
      </Panel>
      {#if choosing}
        <SelectionBar
          chosen={selected.filter((login) => foundLogins.has(login)).length}
          total={found.length}
          count={liveSelection(
            selected.length,
            streamers.length,
            t.channel_points_selected_none(),
            (count) =>
              t.channel_points_selected_count({ count, formattedCount: strong(number(count)) }),
          )}
          onall={selectFound}
          oncancel={stopChoosing}
          ondone={stopChoosing}
          data-channel-selection-bar
        >
          {#snippet actions()}
            <TextButton
              label={t.common_edit()}
              icon={IconName.EDIT}
              variant={ButtonVariant.OUTLINE}
              size={ButtonSize.MD}
              type={ButtonType.BUTTON}
              disabled={false}
              reason={selected.length > 0 ? undefined : t.channel_points_edit_none()}
              onclick={() => (grouping = true)}
            />
            <TextButton
              label={t.confirm_remove()}
              icon={IconName.TRASH}
              variant={ButtonVariant.DANGER_GHOST}
              size={ButtonSize.MD}
              type={ButtonType.BUTTON}
              disabled={false}
              reason={removable.length > 0
                ? undefined
                : selected.length > 0 && reserved
                  ? reserved.keep
                  : t.channel_points_remove_none()}
              onclick={() => (removingSelected = true)}
            />
          {/snippet}
        </SelectionBar>
      {/if}
    {/if}
  {/if}
</PageBody>

{#snippet pointsOffMessage()}
  <FeatureOff
    icon={PAGE_ICONS[Page.ACCOUNT_POINTS]}
    title={t.points_off_title()}
    text={t.points_off_text({ setting: linkMarker(0) })}
    links={[{ label: POINTS_SWITCH.label(), open: () => openPointsMaster(account.id) }]}
    action={t.farm_off_action()}
    onaction={() => openPointsMaster(account.id)}
    turnOn={turnOnAlone(account, [POINTS_SWITCH])}
  />
{/snippet}

{#snippet addStep()}
  <TextButton
    label={t.channel_points_add_title()}
    icon={IconName.PLUS}
    variant={ButtonVariant.PRIMARY}
    size={ButtonSize.SM}
    type={ButtonType.BUTTON}
    disabled={false}
    onclick={() => (adding = true)}
  />
{/snippet}

{#snippet importStep()}
  <TextButton
    label={t.channel_points_import()}
    icon={IconName.IMPORT}
    variant={ButtonVariant.OUTLINE}
    size={ButtonSize.SM}
    type={ButtonType.BUTTON}
    disabled={false}
    onclick={() => (importing = true)}
  />
{/snippet}

{#snippet staysOut()}
  <p class="text-hint text-muted-foreground" data-follow-sync-note>
    <RichText text={t.follow_sync_removal_note({ setting: strong(t.follow_sync_title()) })} />
  </p>
{/snippet}

{#snippet stayOut()}
  <p class="text-hint text-muted-foreground" data-follow-sync-note>
    <RichText text={t.follow_sync_removal_note_many({ setting: strong(t.follow_sync_title()) })} />
  </p>
{/snippet}

{#snippet supportStep()}
  {#if offer}<SupportOfferButtons {offer} />{/if}
{/snippet}

<ConfirmDialog
  open={removing !== null}
  title={t.confirm_remove_streamer_title()}
  text={t.confirm_remove_streamer_text({ streamer: personMarker(0) })}
  people={[
    {
      name: removingChannel?.display_name ?? removing ?? "",
      avatar: removingChannel?.avatar_url,
      channel: removing,
    },
  ]}
  confirmLabel={t.confirm_remove()}
  busyLabel={t.confirm_removing()}
  confirmIcon={IconName.TRASH}
  confirmVariant={ButtonVariant.DANGER}
  busy={false}
  extra={syncOn ? staysOut : undefined}
  onconfirm={() => {
    if (removing) {
      remove(removing);
    }

    removing = null;
  }}
  oncancel={() => (removing = null)}
/>

<ConfirmDialog
  open={removingSelected}
  title={t.confirm_remove_streamers_title()}
  text={t.confirm_remove_streamers_text({
    count: removable.length,
    streamerCount: strong(number(removable.length)),
  })}
  people={[]}
  confirmLabel={t.confirm_remove()}
  busyLabel={t.confirm_removing()}
  confirmIcon={IconName.TRASH}
  confirmVariant={ButtonVariant.DANGER}
  busy={false}
  extra={syncOn ? stayOut : undefined}
  onconfirm={removeSelected}
  oncancel={() => (removingSelected = false)}
/>

<StreamerDialog
  open={editing !== null}
  {account}
  login={editing ?? ""}
  known={editing ? channelOf(editing) : undefined}
  onclose={() => (editing = null)}
/>

<ImportDialog
  open={importing || adding}
  accounts={[account]}
  start={adding ? ImportSource.SEARCH : ImportSource.FOLLOWS}
  onclose={() => {
    importing = false;
    adding = false;
  }}
/>

<GroupEditDialog
  open={grouping}
  {account}
  logins={selected}
  {channelOf}
  onsave={saveGroup}
  onclose={() => (grouping = false)}
/>
