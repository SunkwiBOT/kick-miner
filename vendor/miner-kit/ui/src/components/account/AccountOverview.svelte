<script lang="ts">
  import { Card } from "$lib/components/ui/card";
  import { accountAlert } from "../../platform/accounts";
  import { PLATFORM_ACCOUNT_PANELS, PLATFORM_PLACES } from "../../platform/page-views";
  import { AccountStatus } from "../../lib/bindings/AccountStatus";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { SlotPurposeKind } from "../../lib/bindings/SlotPurposeKind";
  import type { SlotViewType } from "../../lib/bindings/SlotViewType";
  import type { SnapshotType } from "../../lib/bindings/SnapshotType";
  import { PauseScope } from "../../lib/accounts/account-state.constants";
  import { PAUSE_LABELS } from "../../lib/accounts/accounts.utils";
  import { turnOnAlone } from "../../lib/accounts/farm-edits";
  import { openCampaignMaster } from "../../lib/accounts/farm-switches";
  import { userPaused } from "../../lib/accounts/account-state.utils";
  import {
    DropPlace,
    PlaceKind,
    type PlaceOffType,
    freeIdleSentence,
    freeSentence,
    placeFacts,
    placeLayout,
    pointsPlaces,
    unreadSentence,
  } from "../../lib/accounts/places.utils";
  import { NoticeKey } from "../../lib/bindings/NoticeKey";
  import { noticeDismissed } from "../../lib/notices/notices.svelte";
  import { number } from "../../lib/format.utils";
  import { recentEvents } from "../../lib/events/events.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { requestAddChannel } from "../../lib/points/add-channel.svelte";
  import { app } from "../../lib/state/app.svelte";
  import { pauseAccounts } from "../../lib/state/pause";
  import { navigate, navigateTab } from "../../lib/state/router";
  import {
    ACCOUNT_DROPS_TAB_PARAM,
    ACCOUNT_POINTS_TAB_PARAM,
    AccountDropsTab,
    AccountPointsTab,
  } from "../../lib/state/routes.constants";
  import { PAGE_ICONS, Page } from "../../lib/state/state.constants";
  import { ticker } from "../../lib/state/ticker.svelte";
  import { strong } from "../../lib/text.utils";
  import AccountActivity from "../AccountActivity.svelte";
  import { CampaignRewards } from "./campaign-rewards.constants";
  import AccountSlotsNotice from "../AccountSlotsNotice.svelte";
  import AccountAlertNotice from "./AccountAlertNotice.svelte";
  import AccountProblemNotice from "./AccountProblemNotice.svelte";
  import SupportOfferButtons from "../SupportOfferButtons.svelte";
  import { supportOffer } from "../../platform/support";
  import JournalTable from "../journal/JournalTable.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import { eventEntry } from "../../lib/journal/journal.utils";
  import { shownEvent } from "../../lib/events/shown.svelte";
  import FaqDialog from "../layout/FaqDialog.svelte";
  import ActionButton from "../ui/ActionButton.svelte";
  import DismissibleNotice from "../ui/DismissibleNotice.svelte";
  import FeatureOff from "../ui/FeatureOff.svelte";
  import Notice from "../ui/Notice.svelte";
  import PageBody from "../ui/PageBody.svelte";
  import Panel from "../ui/Panel.svelte";
  import RichText from "../ui/RichText.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import TextLink from "../ui/TextLink.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { LinkSize } from "../ui/link.constants";
  import { NoticeTone } from "../ui/ui.constants";
  import { RECENT_MAX } from "./account.constants";
  import UpcomingCampaigns from "./UpcomingCampaigns.svelte";
  import WaitingChannels from "./WaitingChannels.svelte";

  type AccountOverviewPropsType = { account: AccountSnapshotType; snapshot: SnapshotType };

  let { account, snapshot }: AccountOverviewPropsType = $props();

  // ! What a place module shows when it watches nothing.
  const ModuleState = {
    WATCHED: "WATCHED",
    FREE: "FREE",
    // ! The Drop's channel is one of the best points channels: it earns their points too.
    DROP_EARNS: "DROP_EARNS",
    // ! A campaign that needs a real watch takes one of the credited places.
    TAKEN: "TAKEN",
    IDLE: "IDLE",
    // ! A place the account's settings close.
    OFF: "OFF",
  } as const;
  type ModuleState = (typeof ModuleState)[keyof typeof ModuleState];

  type ModuleType = {
    kind: PlaceKind;
    slot: SlotViewType | null;
    state: ModuleState;
    last: boolean;
    off: PlaceOffType | null;
  };

  const facts = $derived(placeFacts(account, PLATFORM_PLACES));
  const offer = $derived(supportOffer?.(account) ?? null);
  const stopped = $derived(
    account.status === AccountStatus.LOGIN_REQUIRED ||
      account.status === AccountStatus.PAUSED ||
      userPaused(account.settings, ticker.now),
  );

  let faqOpen = $state(false);
  const faqEntries = $derived([
    {
      question: t.faq_two_installs_question(),
      answer: t.faq_two_installs_answer(),
    },
  ]);

  const modules = $derived.by<ModuleType[]>(() => {
    const places = placeLayout(facts, PLATFORM_PLACES);
    const dropSlot = account.slots.find((s) => s.purpose.kind === SlotPurposeKind.DROP) ?? null;
    const pointsSlots = account.slots.filter((s) => s.purpose.kind === SlotPurposeKind.POINTS);
    const either = places.some((place) => place.kind === PlaceKind.EITHER);
    const eitherSlot = either ? (dropSlot ?? pointsSlots.shift() ?? null) : null;
    const eitherPoints = either && eitherSlot?.purpose.kind === SlotPurposeKind.POINTS;
    const lastPoints = places.findLastIndex(
      (place) => place.kind === PlaceKind.POINTS && !place.off,
    );
    const pointsModules = places.filter(
      (place) => place.kind === PlaceKind.POINTS && !place.off,
    ).length;
    // ! The points places the mode leaves right now, the first place's own one aside.
    const capacity = Math.min(
      pointsModules,
      pointsPlaces(facts) - (either && (eitherPoints || !dropSlot) ? 1 : 0),
    );
    const dropEarns =
      facts.drop === DropPlace.BESIDE && account.capacity === facts.credited ? 1 : 0;
    let index = 0;

    return places.map(({ kind, off }, position) => {
      const last = position === lastPoints;

      if (off) {
        return { kind, slot: null, state: ModuleState.OFF, last: false, off };
      }

      if (kind !== PlaceKind.POINTS) {
        const slot = kind === PlaceKind.DROP ? dropSlot : eitherSlot;

        return { kind, slot, state: slot ? ModuleState.WATCHED : ModuleState.IDLE, last, off };
      }

      const at = index++;
      const slot = pointsSlots.at(at) ?? null;

      if (slot) {
        return { kind, slot, state: ModuleState.WATCHED, last, off };
      }

      const state = stopped
        ? ModuleState.IDLE
        : at >= capacity
          ? ModuleState.TAKEN
          : at < pointsSlots.length + dropEarns
            ? ModuleState.DROP_EARNS
            : ModuleState.FREE;

      return { kind, slot: null, state, last, off };
    });
  });

  // ! The Drop or badge place on the left, the wider; the points places stacked on the right.
  const first = $derived(modules.at(0));
  const stacked = $derived(modules.slice(1));

  const TITLES: Record<PlaceKind, () => string> = {
    [PlaceKind.DROP]: () => t.overview_place_drops(),
    [PlaceKind.POINTS]: () => t.overview_place_points(),
    [PlaceKind.EITHER]: () => t.overview_place_either(),
  };

  const ICONS: Record<PlaceKind, IconName> = {
    [PlaceKind.DROP]: IconName.GIFT,
    [PlaceKind.POINTS]: IconName.CHANNEL_POINTS,
    [PlaceKind.EITHER]: IconName.GIFT,
  };

  const unread = $derived(unreadSentence(facts.unread));
  const credited = $derived({ count: facts.credited, formattedCount: strong(facts.credited) });

  const freeClosed = $derived(noticeDismissed(account, NoticeKey.FREE_PLACES));
  // ! A title is plain text: its count shows as written, never through the sentence's bold marks.
  const freeTitle = $derived(t.overview_free_title({ count: 1, formattedCount: number(1) }));

  const emptyNow = (module: ModuleType): string => {
    if (stopped) {
      return t.overview_now_stopped();
    }

    switch (module.state) {
      case ModuleState.FREE:
        return freeIdleSentence(facts);
      case ModuleState.DROP_EARNS:
        return t.overview_now_drop_earns(credited);
      case ModuleState.TAKEN:
        return t.overview_now_taken(credited);
      default:
        break;
    }

    if (unread) {
      return unread;
    }

    return module.kind === PlaceKind.DROP
      ? t.overview_now_no_campaign()
      : t.overview_now_no_channel();
  };

  const farmHalf = $derived(
    facts.drop === DropPlace.OFF ? null : PLATFORM_PLACES.farmHalf(account),
  );

  const events = $derived(
    recentEvents(
      app.liveEvents,
      snapshot.recent_events,
      (e) => e.account_id === account.id,
      RECENT_MAX,
    ),
  );

  const alert = $derived(accountAlert(account));

  let pausing = $state(false);

  const pause = async (): Promise<void> => {
    pausing = true;
    await pauseAccounts(PauseScope.ACCOUNT, [account], null);
    pausing = false;
  };
</script>

<!-- ! Under the farmed campaign's name and its game link (shown once, in `AccountActivity`
     itself): the campaign's « Why? » and its dates, like the next ones. -->
{#snippet placeOff(module: ModuleType, off: PlaceOffType)}
  <FeatureOff
    icon={ICONS[module.kind]}
    title={off.title}
    text={off.text}
    links={off.links(account.id)}
    action={t.overview_open_setting()}
    onaction={() => off.open(account.id)}
    turnOn={turnOnAlone(account, off.switches)}
    compact
    data-place-off={module.kind}
  />
{/snippet}

{#snippet freeActions()}
  <!-- ! Every action this free place offers, together in one row under its sentence. -->
  {#if offer}<SupportOfferButtons {offer} />{/if}
  <TextButton
    label={t.channel_points_add_title()}
    icon={IconName.PLUS}
    variant={ButtonVariant.OUTLINE}
    size={ButtonSize.SM}
    type={ButtonType.BUTTON}
    disabled={false}
    onclick={() => requestAddChannel(account.id)}
  />
{/snippet}

{#snippet freeHelp()}{@render freeNotice(true)}{/snippet}

{#snippet freeNotice(help: boolean)}
  <DismissibleNotice
    accounts={[account]}
    notice={NoticeKey.FREE_PLACES}
    tone={NoticeTone.TIP}
    label={freeTitle}
    title={freeTitle}
    text={freeSentence(facts, 1, offer)}
    actions={freeActions}
    {help}
  />
{/snippet}

{#snippet placeModule(module: ModuleType)}
  {#if module.off}
    {@render placeOff(module, module.off)}
  {:else}
    <Panel
      title={TITLES[module.kind]()}
      class="min-w-0"
      help={module.state === ModuleState.FREE && !unread ? freeHelp : undefined}
    >
      {#snippet actions()}
        {#if module.kind === PlaceKind.POINTS}
          <TextButton
            label={t.overview_your_channels()}
            icon={PAGE_ICONS[Page.ACCOUNT_POINTS]}
            variant={ButtonVariant.OUTLINE}
            size={ButtonSize.SM}
            type={ButtonType.BUTTON}
            disabled={false}
            onclick={() =>
              navigateTab(
                Page.ACCOUNT_POINTS,
                ACCOUNT_POINTS_TAB_PARAM,
                AccountPointsTab.STREAMERS,
                account.id,
              )}
          />
        {:else}
          <TextButton
            label={t.overview_manage_order()}
            icon={IconName.LIST_ORDERED}
            variant={ButtonVariant.OUTLINE}
            size={ButtonSize.SM}
            type={ButtonType.BUTTON}
            disabled={false}
            onclick={() =>
              navigateTab(
                Page.ACCOUNT_DROPS,
                ACCOUNT_DROPS_TAB_PARAM,
                AccountDropsTab.ORDER,
                account.id,
              )}
          />
        {/if}
      {/snippet}
      <div
        class="flex flex-col gap-3"
        data-place-module={module.kind}
        data-place-state={module.state}
      >
        <h3 class="text-xs font-semibold tracking-wide text-success-emphasis uppercase">
          {t.overview_now()}
        </h3>
        {#if module.state === ModuleState.FREE && !freeClosed && !unread}
          {@render freeNotice(false)}
        {:else if module.slot}
          <div class="overflow-hidden rounded-lg border">
            <AccountActivity
              {account}
              slots={[module.slot]}
              notice={false}
              rewards={CampaignRewards.LIST}
            />
          </div>
        {:else}
          <div class="rounded-lg border px-4 py-3 text-hint text-muted-foreground">
            <RichText text={emptyNow(module)} />
          </div>
        {/if}
        {#if module.kind !== PlaceKind.POINTS && farmHalf}
          <p class="text-hint text-muted-foreground" data-farm-half>
            <RichText
              text={farmHalf.text}
              links={[
                {
                  label: farmHalf.setting,
                  open: () => openCampaignMaster(account.id, farmHalf.off),
                },
              ]}
            />
          </p>
        {/if}
        {#if module.kind !== PlaceKind.POINTS}
          <UpcomingCampaigns {account} empty={unread ?? t.overview_next_empty_drops()} />
        {/if}
        {#if module.kind === PlaceKind.EITHER || module.last}
          <h3 class="mt-1 text-xs font-semibold tracking-wide text-muted-foreground uppercase">
            {t.overview_waiting()}
          </h3>
          <WaitingChannels {account} empty={unread ?? t.overview_next_empty_points()} />
        {/if}
      </div>
    </Panel>
  {/if}
{/snippet}

{#snippet pauseHere()}
  <ActionButton
    icon={IconName.PAUSE}
    label={PAUSE_LABELS[PauseScope.ACCOUNT]()}
    busyLabel={t.action_pausing()}
    busy={pausing}
    disabled={false}
    variant={ButtonVariant.OUTLINE}
    size={ButtonSize.SM}
    type={ButtonType.BUTTON}
    onclick={pause}
  />
{/snippet}

{#snippet elsewhereAfter()}
  <TextLink
    text={t.overview_more_info()}
    target={{ open: () => (faqOpen = true) }}
    size={LinkSize.SM}
  />
{/snippet}

<PageBody>
  {#if account.problem && account.status !== AccountStatus.LOGIN_REQUIRED}
    <AccountProblemNotice {account} problem={account.problem} settings={snapshot.settings} />
  {/if}
  {#if alert}
    <AccountAlertNotice {account} {alert} />
  {/if}
  {#if account.duplicate_elsewhere}
    <Notice
      tone={NoticeTone.WARNING}
      text={t.account_elsewhere_banner()}
      after={elsewhereAfter}
      actions={userPaused(account.settings, ticker.now) ? undefined : pauseHere}
    />
  {/if}

  {#if stopped || account.slots.length === 0}
    <Card class="flex-row flex-wrap items-center gap-2.5 px-5 py-4 text-hint text-muted-foreground">
      <AccountSlotsNotice {account} alone={true} />
    </Card>
  {/if}

  <div class="@container">
    <div
      class="grid items-start gap-5 @4xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]"
      data-place-modules={modules.length}
    >
      {#if first}{@render placeModule(first)}{/if}
      <div class="flex min-w-0 flex-col gap-5">
        {#each stacked as module, position (position)}{@render placeModule(module)}{/each}
        <!-- ! A platform's own panels under the places, above the activity that grows long: in view
             without scrolling past it. -->
        {#each PLATFORM_ACCOUNT_PANELS as AccountPanel, index (index)}<AccountPanel
            {account}
            {unread}
          />{/each}
        <Panel title={t.overview_recent()} class="min-w-0">
          {#snippet actions()}
            <TextButton
              label={t.nav_history()}
              icon={PAGE_ICONS[Page.ACCOUNT_HISTORY]}
              variant={ButtonVariant.OUTLINE}
              size={ButtonSize.SM}
              type={ButtonType.BUTTON}
              disabled={false}
              onclick={() => navigate(Page.ACCOUNT_HISTORY)}
            />
          {/snippet}
          {#if events.length === 0}
            <EmptyState text={t.history_empty()} />
          {:else}
            <JournalTable
              entries={events.map((e) => eventEntry(shownEvent(e)))}
              showAccount={false}
              technical={false}
              loading={false}
              loadingMore={false}
            />
          {/if}
        </Panel>
      </div>
    </div>
  </div>
</PageBody>

<FaqDialog open={faqOpen} entries={faqEntries} onclose={() => (faqOpen = false)} />
