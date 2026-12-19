<script lang="ts">
  import { Card } from "$lib/components/ui/card";
  import { accountAlert } from "../../platform/accounts";
  import { PLATFORM_ACCOUNT_PANELS, PLATFORM_PLACES } from "../../platform/page-views";
  import PanelColumns from "../ui/PanelColumns.svelte";
  import { AccountStatus } from "../../lib/bindings/AccountStatus";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { CampaignType } from "../../lib/bindings/CampaignType";
  import { SlotPurposeKind } from "../../lib/bindings/SlotPurposeKind";
  import type { SlotViewType } from "../../lib/bindings/SlotViewType";
  import type { SnapshotType } from "../../lib/bindings/SnapshotType";
  import { accountProblemText } from "../../lib/accounts/account-problem.utils";
  import { AccountState } from "../../lib/bindings/AccountState";
  import { accountState, userPaused } from "../../lib/accounts/account-state.utils";
  import { queueStateView } from "../../lib/accounts/campaign-states.utils";
  import {
    DropPlace,
    FreeReason,
    PlaceKind,
    type PlaceOffType,
    freeReason,
    freeSentence,
    placeFacts,
    placeLayout,
    pointsPlaces,
  } from "../../lib/accounts/places.utils";
  import { NoticeKey } from "../../lib/bindings/NoticeKey";
  import { noticeDismissed } from "../../lib/notices/notices.svelte";
  import { number } from "../../lib/format.utils";
  import { campaignDates, queueWhy } from "../../lib/accounts/why.utils";
  import { recentEvents } from "../../lib/events/events.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { requestAddChannel } from "../../lib/points/add-channel.svelte";
  import { app } from "../../lib/state/app.svelte";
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
  import AccountSlotsNotice from "../AccountSlotsNotice.svelte";
  import SupportOfferButtons from "../SupportOfferButtons.svelte";
  import { supportOffer } from "../../platform/support";
  import ActivityFeed from "../ActivityFeed.svelte";
  import FaqDialog from "../layout/FaqDialog.svelte";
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
  import { NoticeTone, PanelWidth } from "../ui/ui.constants";
  import { RECENT_MAX } from "./account.constants";
  import UpcomingCampaigns from "./UpcomingCampaigns.svelte";
  import WaitingChannels from "./WaitingChannels.svelte";
  import WhyBadge from "./WhyBadge.svelte";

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
    account.status === AccountStatus.LOGIN_REQUIRED || userPaused(account.settings, ticker.now),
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

  const credited = $derived({ count: facts.credited, formattedCount: strong(facts.credited) });

  // ! A free place whose tip was closed says only why it is free, in the muted look.
  const FREE_IDLE: Record<FreeReason, () => string> = {
    [FreeReason.EMPTY_LIST]: () => t.overview_idle_list_empty(),
    [FreeReason.OFFLINE]: () => t.overview_idle_list_offline(),
  };
  const freeClosed = $derived(noticeDismissed(account, NoticeKey.FREE_PLACES));
  // ! A title is plain text: its count shows as written, never through the sentence's bold marks.
  const freeTitle = $derived(t.overview_free_title({ count: 1, formattedCount: number(1) }));

  const emptyNow = (module: ModuleType): string => {
    if (stopped) {
      return t.overview_now_stopped();
    }

    switch (module.state) {
      case ModuleState.FREE:
        return FREE_IDLE[freeReason(facts)]();
      case ModuleState.DROP_EARNS:
        return t.overview_now_drop_earns(credited);
      case ModuleState.TAKEN:
        return t.overview_now_taken(credited);
      default:
        break;
    }

    return module.kind === PlaceKind.DROP
      ? t.overview_now_no_campaign()
      : t.overview_now_no_channel();
  };

  const farmHalf = $derived(
    facts.drop === DropPlace.OFF ? null : PLATFORM_PLACES.farmHalf(account),
  );

  const upcoming = $derived(
    account.queue.filter(
      (item) => !account.slots.some((slot) => slot.drop?.campaign_id === item.campaign_id),
    ),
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
</script>

<!-- ! Under the farmed campaign's name and its game link (shown once, in `AccountActivity`
     itself): the campaign's « Why? » and its dates, like the next ones. -->
{#snippet nowDetails(campaign: CampaignType)}
  {@const item = account.queue.find((entry) => entry.campaign_id === campaign.id)}
  <span class="flex min-w-0 flex-col gap-1.5" data-now-why>
    <span class="flex flex-wrap items-center gap-x-3 gap-y-1.5">
      {#if item}
        {@const why = queueWhy(item, queueStateView(account, item, ticker.now))}
        <WhyBadge title={t.overview_why_campaign()} reasons={why.reasons} delays={why.delays} />
      {/if}
      <span class="text-xs text-muted-foreground" data-campaign-dates>
        <RichText text={campaignDates(campaign.starts_at, campaign.ends_at)} />
      </span>
    </span>
  </span>
{/snippet}

{#snippet placeOff(module: ModuleType, off: PlaceOffType)}
  <FeatureOff
    icon={ICONS[module.kind]}
    title={off.title}
    text={off.text}
    action={t.overview_open_setting()}
    onaction={() => off.open(account.id)}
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
      help={module.state === ModuleState.FREE ? freeHelp : undefined}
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
        {#if module.state === ModuleState.FREE && !freeClosed}
          {@render freeNotice(false)}
        {:else if module.slot}
          <div class="overflow-hidden rounded-lg border">
            <AccountActivity
              {account}
              slots={[module.slot]}
              notice={false}
              details={nowDetails}
              allRewards={true}
            />
          </div>
        {:else}
          <div class="rounded-lg border px-4 py-3 text-hint text-muted-foreground">
            <RichText text={emptyNow(module)} />
          </div>
        {/if}
        {#if module.kind !== PlaceKind.POINTS && farmHalf}
          <p class="text-hint text-muted-foreground" data-farm-half>
            <RichText text={farmHalf} />
          </p>
        {/if}
        {#if module.kind !== PlaceKind.POINTS}
          <h3 class="mt-1 text-xs font-semibold tracking-wide text-muted-foreground uppercase">
            {t.overview_next()}
          </h3>
          <UpcomingCampaigns {account} items={upcoming} empty={t.overview_next_empty_drops()} />
        {/if}
        {#if module.kind === PlaceKind.EITHER || module.last}
          <h3 class="mt-1 text-xs font-semibold tracking-wide text-muted-foreground uppercase">
            {t.overview_waiting()}
          </h3>
          <WaitingChannels {account} empty={t.overview_next_empty_points()} />
        {/if}
      </div>
    </Panel>
  {/if}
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
    <Notice
      tone={accountState(account, ticker.now) === AccountState.ERROR
        ? NoticeTone.DANGER
        : NoticeTone.WARNING}
      text={accountProblemText(account.problem, account, snapshot.settings)}
    />
  {/if}
  {#if alert}
    <Notice tone={NoticeTone.DANGER} text={alert} />
  {/if}
  {#if account.duplicate_elsewhere}
    <Notice tone={NoticeTone.WARNING} text={t.account_elsewhere_banner()} after={elsewhereAfter} />
  {/if}

  {#if stopped || account.slots.length === 0}
    <Card class="flex-row flex-wrap items-center gap-2.5 px-5 py-4 text-hint text-muted-foreground">
      <AccountSlotsNotice {account} />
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
          <ActivityFeed {events} showAccount={false} wide={false} empty={t.history_empty()} />
        </Panel>
      </div>
    </div>
  </div>

  {#if PLATFORM_ACCOUNT_PANELS.length > 0}
    <PanelColumns width={PanelWidth.XL}>
      {#each PLATFORM_ACCOUNT_PANELS as AccountPanel, index (index)}<AccountPanel
          {account}
        />{/each}
    </PanelColumns>
  {/if}
</PageBody>

<FaqDialog open={faqOpen} entries={faqEntries} onclose={() => (faqOpen = false)} />
