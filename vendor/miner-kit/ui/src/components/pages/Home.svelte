<script lang="ts">
  import { accountName } from "../../lib/accounts/account-name";
  import { cn } from "$lib/utils";
  import { noAccountsText } from "../../platform/accounts";
  import { PauseScope } from "../../lib/accounts/account-state.constants";
  import { maxWatchedChannelsParams } from "../../lib/accounts/slots.utils";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { CommandName } from "../../lib/bindings/CommandName";
  import { EventKind } from "../../lib/bindings/EventKind";
  import type { SnapshotType } from "../../lib/bindings/SnapshotType";
  import { sameValue } from "../../lib/compare.utils";
  import { recentEvents } from "../../lib/events/events.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { PAGE_ICONS, Page } from "../../lib/state/state.constants";
  import { app } from "../../lib/state/app.svelte";
  import {
    homeSelection,
    startHomeSelection,
    stopHomeSelection,
  } from "../../lib/state/home-selection.svelte";
  import { navigate, openTab, showTab } from "../../lib/state/router";
  import { run } from "../../lib/state/session";
  import JournalTable from "../journal/JournalTable.svelte";
  import { eventEntry } from "../../lib/journal/journal.utils";
  import { shownEvent } from "../../lib/events/shown.svelte";
  import HomeCard from "../home/HomeCard.svelte";
  import HomeList from "../home/HomeList.svelte";
  import HomeSelectionBar from "../home/HomeSelectionBar.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import PageBody from "../ui/PageBody.svelte";
  import PageHeader from "../ui/PageHeader.svelte";
  import Panel from "../ui/Panel.svelte";
  import PauseControl from "../ui/PauseControl.svelte";
  import QuietWindowBadge from "../ui/QuietWindowBadge.svelte";
  import Segmented from "../ui/Segmented.svelte";
  import SortableNumbers from "../ui/SortableNumbers.svelte";
  import { Sortable } from "../ui/sortable.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { IconName } from "../../lib/icons.constants";
  import { MenuAlign } from "../ui/menu.constants";
  import { HOME_VIEW_PARAM, HOME_VIEWS, HomeView, RECENT_MAX } from "./home.constants";
  import PinnedRulesNotice from "../PinnedRulesNotice.svelte";
  import UpdateNotificationsBanner from "../updates/UpdateNotificationsBanner.svelte";

  type HomePropsType = { snapshot: SnapshotType };

  let { snapshot }: HomePropsType = $props();

  const events = $derived(
    recentEvents(
      app.liveEvents,
      snapshot.recent_events,
      (e) => e.kind !== EventKind.DROP_PROGRESS,
      RECENT_MAX,
    ),
  );

  const order = (accounts: AccountSnapshotType[]): string[] => accounts.map((a) => a.id);

  const sortable = new Sortable<AccountSnapshotType>({
    items: () => snapshot.accounts,
    key: (account) => account.id,
    name: (account) => accountName(account),
    onreorder: (next) =>
      void run({ command: CommandName.REORDER_ACCOUNTS, account_ids: order(next) }),
    pinned: () => false,
  });

  // ! The order the accounts had when the mode began, which « Cancel » puts back.
  let orderAtStart = $state<string[]>([]);

  const startEditing = (): void => {
    orderAtStart = order(snapshot.accounts);
    startHomeSelection();
  };

  const cancelEditing = (): void => {
    sortable.cancel();

    const now = sortable.shown;
    const back = [
      ...orderAtStart.filter((id) => now.includes(id)),
      ...now.filter((id) => !orderAtStart.includes(id)),
    ];

    if (!sameValue(back, now)) {
      void run({ command: CommandName.REORDER_ACCOUNTS, account_ids: back });
    }

    stopHomeSelection();
  };

  // ! « Done » keeps the positions typed in the number mode, as its own « Save » would.
  const finishEditing = (): void => {
    if (sortable.numbering) {
      sortable.save();
    }

    stopHomeSelection();
  };

  $effect(() => () => stopHomeSelection());

  const editing = $derived(homeSelection.on);

  // ! The list holds an account on one row only from a container width on: narrower, the cards
  // show and « List » greys out. A probe shown from that same width tells, so the width lives in
  // the theme's breakpoint alone.
  let room = $state(0);
  let probe = $state<HTMLElement | null>(null);
  const listFits = $derived(
    room > 0 && probe !== null && getComputedStyle(probe).display !== "none",
  );

  const chosenView = $derived(openTab(HOME_VIEW_PARAM, HOME_VIEWS, HomeView.LIST));
  const view = $derived(listFits ? chosenView : HomeView.GRID);
</script>

<PageBody>
  {#if snapshot.accounts.length === 0}
    <EmptyState
      title={t.dashboard_no_accounts_title()}
      text={noAccountsText()}
      icon={IconName.USERS}
    >
      {#snippet action()}
        <TextButton
          label={t.accounts_add()}
          icon={IconName.PLUS}
          variant={ButtonVariant.PRIMARY}
          size={ButtonSize.MD}
          type={ButtonType.BUTTON}
          disabled={false}
          onclick={() => (app.loginDialog = true)}
        />
      {/snippet}
    </EmptyState>
  {:else}
    <PageHeader intro={t.home_rules(maxWatchedChannelsParams())}>
      {#snippet actions()}
        <QuietWindowBadge />
        <span data-home-view-toggle>
          <Segmented
            value={view}
            options={[
              {
                value: HomeView.LIST,
                label: t.home_view_list(),
                icon: IconName.LIST,
                disabled: !listFits,
                tip: listFits ? undefined : t.home_view_list_narrow(),
              },
              { value: HomeView.GRID, label: t.home_view_grid(), icon: IconName.GRID },
            ]}
            label={t.home_view()}
            onchange={(next) => showTab(HOME_VIEW_PARAM, next)}
          />
        </span>
        <PauseControl accounts={snapshot.accounts} scope={PauseScope.ALL} align={MenuAlign.RIGHT} />
        {#if !editing}
          <TextButton
            label={t.selection_start()}
            icon={IconName.EDIT}
            variant={ButtonVariant.OUTLINE}
            size={ButtonSize.MD}
            type={ButtonType.BUTTON}
            disabled={false}
            onclick={startEditing}
          />
        {/if}
      {/snippet}
    </PageHeader>
    <UpdateNotificationsBanner />
    <PinnedRulesNotice accounts={snapshot.accounts} />
    <div class="@container/home-view" bind:clientWidth={room} data-home-view={view.toLowerCase()}>
      <span class="hidden @4xl/home-view:inline" bind:this={probe} aria-hidden="true"></span>
      {#if view === HomeView.LIST}
        <HomeList {editing} {sortable} />
      {:else}
        <!-- ! Columns, not a grid: each card keeps its own height instead of the tallest of its row. -->
        <div
          class="columns-[460px] gap-5"
          role="list"
          aria-label={t.nav_accounts()}
          {@attach sortable.zone}
        >
          {#each sortable.entries as entry, index (entry.id)}
            {@const a = sortable.itemOf(entry) as AccountSnapshotType}
            <!-- ! The gap is the wrapper's padding, not a margin on the card: WebKitGTK carries a
                 card's margin and bottom edge into the next column despite break-inside: avoid. -->
            <div
              class={cn("break-inside-avoid pb-5 last:pb-0", sortable.rowClass(entry))}
              role="listitem"
              aria-label={accountName(a)}
              data-home-card={a.id}
            >
              <HomeCard account={a} {index} {editing} {sortable} />
            </div>
          {/each}
        </div>
      {/if}
      <SortableNumbers {sortable} />
    </div>

    <Panel title={t.dashboard_recent()}>
      {#snippet actions()}
        <TextButton
          label={t.nav_history()}
          icon={PAGE_ICONS[Page.HISTORY]}
          variant={ButtonVariant.OUTLINE}
          size={ButtonSize.SM}
          type={ButtonType.BUTTON}
          disabled={false}
          onclick={() => navigate(Page.HISTORY)}
        />
      {/snippet}
      {#if events.length === 0}
        <EmptyState text={t.history_empty()} />
      {:else}
        <JournalTable
          entries={events.map((e) => eventEntry(shownEvent(e)))}
          showAccount={true}
          technical={false}
          loading={false}
          loadingMore={false}
        />
      {/if}
    </Panel>
    {#if editing}
      <HomeSelectionBar
        accounts={snapshot.accounts}
        oncancel={cancelEditing}
        ondone={finishEditing}
      />
    {/if}
  {/if}
</PageBody>
