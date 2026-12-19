<script lang="ts">
  import { type Snippet, untrack } from "svelte";

  import EmptyState from "./ui/EmptyState.svelte";
  import Notice from "./ui/Notice.svelte";
  import { NoticeTone } from "./ui/ui.constants";
  import { Skeleton } from "$lib/components/ui/skeleton";
  import {
    Table,
    TableBody,
    TableCell,
    TableHead,
    TableHeader,
    TableRow,
  } from "$lib/components/ui/table";
  import { saveJournalFile } from "../lib/api/client";
  import { isTauri } from "../lib/api/tauri";
  import type { EventKind } from "../lib/bindings/EventKind";
  import type { MinerEventType } from "../lib/bindings/MinerEventType";
  import { LogLevel } from "../lib/bindings/LogLevel";
  import type { RequestKind } from "../lib/bindings/RequestKind";
  import { ensureChannels, knownChannels } from "../lib/channels/channels.svelte";
  import { catalogueCategory } from "../lib/catalogue/categories.utils";
  import { describeError } from "../lib/errors/errors.utils";
  import { EVENT_ICONS, MINING_TYPE_ALL, MINING_TYPE_PARAM } from "../lib/events/events.constants";
  import {
    EVENT_KIND_LABELS,
    MINING_TYPE_FILTERS,
    KIND_GROUP_LABELS,
  } from "../lib/events/labels.utils";
  import { kindGroupsOf } from "../lib/events/events.utils";
  import { shownEvent, unnamedChannels } from "../lib/events/shown.svelte";
  import { t } from "../lib/i18n/i18n.svelte";
  import { JournalFeed } from "../lib/journal/journal-feed.svelte";
  import {
    JOURNAL_LEVELS,
    JournalEntryKind,
    JournalExportView,
    LINES_SOURCE,
  } from "../lib/journal/journal.constants";
  import { ExportFormat } from "../lib/bindings/ExportFormat";
  import {
    eventLevel,
    journalCsv,
    journalJson,
    journalExport,
    journalReport,
    LEVEL_LABELS,
    type JournalEntryType,
  } from "../lib/journal/journal.utils";
  import { DESKTOP_ONLY_KINDS, REQUEST_KIND_GROUPS } from "../lib/requests/requests.constants";
  import {
    REQUEST_KIND_GROUP_LABELS,
    REQUEST_KIND_HINTS,
    REQUEST_KIND_LABELS,
  } from "../lib/requests/requests.utils";
  import { app } from "../lib/state/app.svelte";
  import { openFilter, openTab, showFilter, showTab } from "../lib/state/router";
  import {
    JOURNAL_LEVEL_FILTER,
    JOURNAL_SOURCE_FILTER,
    JOURNAL_TAB_PARAM,
    JOURNAL_TYPE_FILTER,
    JournalTab,
  } from "../lib/state/routes.constants";
  import { ToastKind } from "../lib/state/state.constants";
  import { toast } from "../lib/state/toasts";
  import { code, linkMarker, plainText, richPlainText, strong } from "../lib/text.utils";
  import { historyView } from "../lib/events/detail.utils";
  import { timePreferences } from "../lib/time/time.svelte";
  import {
    HISTORY_EVENT_MIN_WIDTH_PX,
    HISTORY_MORE_SKELETON_ROWS,
    HISTORY_SKELETON_ROWS,
  } from "./history.constants";
  import HistoryEvent from "./HistoryEvent.svelte";
  import TechnicalRow from "./journal/TechnicalRow.svelte";
  import CopyMenu from "./journal/CopyMenu.svelte";
  import LoadMoreSentinel from "./ui/LoadMoreSentinel.svelte";
  import MultiSelect from "./ui/MultiSelect.svelte";
  import RichText from "./ui/RichText.svelte";
  import Segmented from "./ui/Segmented.svelte";
  import Filter from "./ui/Filter.svelte";
  import FilterBar from "./ui/FilterBar.svelte";
  import { IconName } from "../lib/icons.constants";
  import { MenuAlign } from "./ui/menu.constants";
  import ExportMenu from "./ui/ExportMenu.svelte";
  import { fetchAllEvents, fetchAllTechnical } from "../lib/journal/journal-all";

  type HistoryListPropsType = {
    accountIds: string[] | undefined;
    showAccount: boolean;
    lead?: Snippet;
  };

  type SourceType = typeof LINES_SOURCE | RequestKind;

  let { accountIds, showAccount, lead }: HistoryListPropsType = $props();

  const miningType = $derived(
    openTab(
      MINING_TYPE_PARAM,
      MINING_TYPE_FILTERS.map((item) => item.value),
      MINING_TYPE_ALL,
    ),
  );

  const JOURNAL_TABS: JournalTab[] = Object.values(JournalTab);
  const tab = $derived(openTab(JOURNAL_TAB_PARAM, JOURNAL_TABS, JournalTab.ACTIVITY));
  const technical = $derived(tab === JournalTab.TECHNICAL);

  const levels = $derived(openFilter(JOURNAL_LEVEL_FILTER, JOURNAL_LEVELS));

  // ! Every kind of every mining type: a kind another type offers keeps its own choice while this
  // type's list changes.
  const ALL_KINDS = [...new Set(kindGroupsOf(MINING_TYPE_ALL).flatMap((entry) => entry.kinds))];
  const shownKinds = $derived(openFilter(JOURNAL_TYPE_FILTER, ALL_KINDS));

  const groups = $derived(kindGroupsOf(miningType));
  const offered = $derived([...new Set(groups.flatMap((entry) => entry.kinds))]);
  const ticked = $derived(offered.filter((kind) => shownKinds.includes(kind)));
  const eventKinds = $derived(ticked.filter((kind) => levels.includes(eventLevel(kind))));

  const kindOptions = $derived(
    groups.flatMap((entry) =>
      entry.kinds.map((kind) => ({
        value: kind,
        label: EVENT_KIND_LABELS[kind](),
        icon: EVENT_ICONS[kind],
        group: KIND_GROUP_LABELS[entry.group](),
      })),
    ),
  );

  const requestGroups = REQUEST_KIND_GROUPS.map((entry) => ({
    group: entry.group,
    kinds: entry.kinds.filter((kind) => isTauri() || !DESKTOP_ONLY_KINDS.has(kind)),
  }));
  const requestKinds = requestGroups.flatMap((entry) => entry.kinds);
  const sources: SourceType[] = [LINES_SOURCE, ...requestKinds];

  const tickedSources = $derived(openFilter(JOURNAL_SOURCE_FILTER, sources));
  const tickedKinds = $derived(requestKinds.filter((kind) => tickedSources.includes(kind)));

  const sourceOptions = $derived([
    {
      value: LINES_SOURCE,
      label: t.journal_source_lines(),
      description: t.journal_source_lines_hint(),
    },
    ...requestGroups.flatMap((entry) =>
      entry.kinds.map((kind) => ({
        value: kind,
        label: REQUEST_KIND_LABELS[kind](),
        description: REQUEST_KIND_HINTS[kind](),
        group: REQUEST_KIND_GROUP_LABELS[entry.group](),
      })),
    ),
  ]);

  const feed = new JournalFeed({
    events: () =>
      technical || eventKinds.length === 0
        ? null
        : {
            account_ids: accountIds,
            category: miningType === MINING_TYPE_ALL ? undefined : miningType,
            kinds: eventKinds.length === offered.length ? undefined : eventKinds,
          },
    lines: () =>
      technical && levels.length > 0 && tickedSources.includes(LINES_SOURCE)
        ? {
            account_ids: accountIds,
            levels: levels.length === JOURNAL_LEVELS.length ? undefined : levels,
          }
        : null,
    requests: () => {
      const failures = levels.includes(LogLevel.ERROR);
      const successes = levels.includes(LogLevel.INFO);

      return technical && tickedKinds.length > 0 && (failures || successes)
        ? {
            query: {
              account_ids: accountIds,
              kinds: tickedKinds.length === requestKinds.length ? undefined : tickedKinds,
              errors_only: (failures && !successes) || undefined,
            },
            succeededOnly: successes && !failures,
          }
        : null;
    },
  });

  const shownEntry = (entry: JournalEntryType): JournalEntryType =>
    entry.kind === JournalEntryKind.EVENT ? { ...entry, event: shownEvent(entry.event) } : entry;

  const shown = $derived(feed.entries.map(shownEntry));

  const showKinds = (values: EventKind[]): void =>
    showFilter(JOURNAL_TYPE_FILTER, ALL_KINDS, [
      ...shownKinds.filter((kind) => !offered.includes(kind)),
      ...values,
    ]);

  const eventText = (event: MinerEventType): string => {
    const { sentence, detail } = historyView(event, app.snapshot?.accounts ?? []);
    const text = richPlainText(sentence.text, sentence.links, sentence.people, sentence.categories);

    return detail.length > 0 ? `${text} (${detail.map(plainText).join(" · ")})` : text;
  };

  const reportOf = (entries: JournalEntryType[]): string =>
    journalReport(entries, {
      accounts: app.snapshot?.accounts ?? [],
      info: app.info,
      zone: timePreferences.zone,
      eventText,
    });

  let exporting = $state(false);

  // ! The export holds what the list shows, the view and its filters included, as the copy does.
  const exportView = async (format: ExportFormat): Promise<void> => {
    exporting = true;

    try {
      const view = technical ? JournalExportView.TECHNICAL : JournalExportView.EVENTS;
      const data = journalExport(shown, view, {
        accounts: app.snapshot?.accounts ?? [],
        info: app.info,
        zone: timePreferences.zone,
        eventText,
        eventPlace: (event) => {
          const login = event.context.channel;
          const channel = login ? knownChannels[login] : undefined;
          const category = event.context.category;

          return {
            channelId: channel?.id || null,
            channelDisplayName: event.context.channel_name ?? channel?.display_name ?? null,
            categoryId: (category && catalogueCategory(category)?.id) || null,
            categorySlug: event.context.category_slug ?? null,
            categoryName: category ?? null,
          };
        },
        sourceLabel: (entry) =>
          entry.kind === JournalEntryKind.LINE
            ? t.journal_source_lines()
            : REQUEST_KIND_LABELS[entry.request.kind](),
      });
      const content = format === ExportFormat.CSV ? journalCsv(data) : journalJson(data);
      const path = await saveJournalFile(content, view, format);

      if (path) {
        toast(ToastKind.SUCCESS, t.export_csv_saved(), {
          description: t.export_saved_to({ path: code(path) }),
        });
      }
    } catch (e: unknown) {
      toast(ToastKind.ERROR, t.action_failed(), { description: describeError(e) });
    } finally {
      exporting = false;
    }
  };

  $effect(() => {
    ensureChannels(unnamedChannels(feed.events));
  });

  let room = $state(0);
  let table = $state<HTMLTableElement | null>(null);
  let eventHead = $state<HTMLTableCellElement | null>(null);
  // ! Every column but the event sizes to its content, so the table's need is measured while it shows and kept while the cards do.
  let tableNeed = $state(0);
  const tableFits = $derived(room >= tableNeed);

  // ! The entries the list holds, unchanged by a refresh that reads the same ones again (every
  // few seconds on the technical tab): a list mounted again then would drop a card's focus,
  // selection and open tip each time.
  const shownKeys = $derived(shown.map((entry) => entry.key).join("\n"));

  // ! New content (a filter, new events) may need less room: the table is tried again, and measured before it paints.
  $effect(() => {
    void shownKeys;

    untrack(() => {
      if (!tableFits) {
        tableNeed = 0;
      }
    });
  });

  // ! Measured on every change of the table's or the event column's size, not only on new
  // entries: a late font, a name read afterwards or a refreshed technical line widens a column
  // without changing the list. A table taken off the page reports no size and is not measured.
  $effect(() => {
    if (!table || !eventHead) {
      return;
    }

    const element = table;
    const head = eventHead;
    const observer = new ResizeObserver(() => {
      if (element.isConnected && head.isConnected) {
        tableNeed = Math.ceil(
          element.getBoundingClientRect().width -
            head.getBoundingClientRect().width +
            HISTORY_EVENT_MIN_WIDTH_PX,
        );
      }
    });

    observer.observe(element);
    observer.observe(head);

    return () => observer.disconnect();
  });
</script>

<!-- ! The Activity and Technical logs are two separate tabs, each with its own list and
export/copy: an event and the log line reporting the same fact never show together. -->
<div class="@container mb-3">
  <div class="flex flex-col gap-2.5">
    <div class="flex flex-wrap items-center gap-3">
      <Segmented
        value={tab}
        label={t.journal_tabs_label()}
        onchange={(next) => showTab(JOURNAL_TAB_PARAM, next)}
        options={[
          { value: JournalTab.ACTIVITY, label: t.journal_tab_activity(), icon: IconName.HISTORY },
          {
            value: JournalTab.TECHNICAL,
            label: t.journal_tab_technical(),
            icon: IconName.CODE,
          },
        ]}
      />
    </div>
    <FilterBar>
      {#snippet filters()}
        {#if lead}{@render lead()}{/if}
        <Filter>
          <MultiSelect
            values={levels}
            options={JOURNAL_LEVELS.map((level) => ({
              value: level,
              label: LEVEL_LABELS[level]?.() ?? level,
            }))}
            label={t.logs_levels()}
            allLabel={t.logs_levels_all()}
            noneLabel={t.logs_levels_none()}
            countLabel={(count) => t.logs_levels_count({ levelCount: strong(count) })}
            align={MenuAlign.LEFT}
            onchange={(next) => showFilter(JOURNAL_LEVEL_FILTER, JOURNAL_LEVELS, next)}
          />
        </Filter>
        {#if technical}
          <Filter>
            <MultiSelect
              values={tickedSources}
              options={sourceOptions}
              label={t.journal_sources()}
              allLabel={t.journal_sources_all()}
              noneLabel={t.journal_sources_none()}
              countLabel={(count) => t.journal_sources_count({ sourceCount: strong(count) })}
              align={MenuAlign.LEFT}
              onchange={(next) => showFilter(JOURNAL_SOURCE_FILTER, sources, next)}
            />
          </Filter>
        {:else}
          <Filter>
            <MultiSelect
              values={ticked}
              options={kindOptions}
              label={t.journal_types()}
              allLabel={t.journal_types_all()}
              noneLabel={t.journal_types_none()}
              countLabel={(count) => t.journal_types_count({ typeCount: strong(count) })}
              align={MenuAlign.LEFT}
              onchange={showKinds}
            />
          </Filter>
        {/if}
      {/snippet}
      {#snippet tabs()}
        {#if !technical}
          <Segmented
            value={miningType}
            options={MINING_TYPE_FILTERS.map((item) => ({
              value: item.value,
              label: item.label(),
              icon: item.icon,
              meaning: item.meaning,
            }))}
            label={t.journal_mining_type()}
            onchange={(next) => showTab(MINING_TYPE_PARAM, next)}
          />
        {/if}
      {/snippet}
      {#snippet actions()}
        <ExportMenu
          label={technical ? t.journal_export : t.journal_export_activity}
          busy={exporting}
          onexport={exportView}
        />
        <CopyMenu
          label={technical ? t.journal_copy_logs : t.journal_copy_activity}
          {shown}
          all={technical
            ? () => fetchAllTechnical(showAccount ? undefined : accountIds)
            : async () =>
                (await fetchAllEvents(showAccount ? undefined : accountIds)).map(shownEntry)}
          allLabel={technical ? t.journal_copy_all : t.journal_copy_all_activity}
          report={reportOf}
        />
      {/snippet}
    </FilterBar>
    {#if technical}
      <p class="text-hint text-muted-foreground"><RichText text={t.journal_technical_hint()} /></p>
    {/if}
  </div>
</div>

{#snippet head()}
  <TableHeader>
    <TableRow class="hover:bg-transparent">
      <TableHead class="pl-0">{t.journal_col_time()}</TableHead>
      {#if showAccount}<TableHead>{t.journal_col_account()}</TableHead>{/if}
      <TableHead
        class="w-full"
        style="min-width: {HISTORY_EVENT_MIN_WIDTH_PX}px"
        bind:ref={eventHead}
      >
        {technical ? t.journal_col_line() : t.journal_col_event()}
      </TableHead>
      {#if technical}
        <TableHead>{t.journal_col_type()}</TableHead>
      {:else}
        <TableHead>{t.journal_col_channel()}</TableHead>
        <TableHead>{t.journal_col_game()}</TableHead>
        <TableHead>{t.journal_col_type()}</TableHead>
        <!-- ! Its name of several words wraps while the table is tight, its chips being narrower. -->
        <TableHead class="whitespace-normal @5xl:whitespace-nowrap">
          {t.journal_col_mining_type()}
        </TableHead>
      {/if}
    </TableRow>
  </TableHeader>
{/snippet}

{#snippet skeleton(rows: number)}
  {#each { length: rows }, index (index)}
    <TableRow class="hover:bg-transparent" aria-hidden="true">
      <TableCell class="pl-0"><Skeleton class="h-3 w-24" /></TableCell>
      {#if showAccount}<TableCell><Skeleton class="h-5 w-20 rounded-full" /></TableCell>{/if}
      <TableCell>
        <span class="flex items-center gap-2.5">
          <Skeleton class="size-7 shrink-0 rounded-md" />
          <Skeleton class="h-3.5 w-2/3" />
        </span>
      </TableCell>
      <TableCell><Skeleton class="h-5 w-24 rounded-full" /></TableCell>
      {#if !technical}
        <TableCell><Skeleton class="h-5 w-24 rounded-full" /></TableCell>
        <TableCell><Skeleton class="h-5 w-20 rounded-full" /></TableCell>
        <TableCell><Skeleton class="h-5 w-24 rounded-full" /></TableCell>
      {/if}
    </TableRow>
  {/each}
{/snippet}

{#snippet cardSkeleton(rows: number)}
  {#each { length: rows }, index (index)}
    <li class="flex gap-2.5 py-3" aria-hidden="true">
      <Skeleton class="size-7 shrink-0 rounded-md" />
      <span class="flex flex-1 flex-col gap-2">
        <Skeleton class="h-3.5 w-4/5" />
        <Skeleton class="h-3 w-1/2" />
      </span>
    </li>
  {/each}
{/snippet}

{#if feed.loading}
  <div class="@container" bind:clientWidth={room}>
    {#if tableFits}
      <Table class="text-hint" bind:ref={table}>
        {@render head()}
        <TableBody>{@render skeleton(HISTORY_SKELETON_ROWS)}</TableBody>
      </Table>
    {:else}
      <ul class="flex flex-col divide-y text-hint">
        {@render cardSkeleton(HISTORY_SKELETON_ROWS)}
      </ul>
    {/if}
  </div>
{:else if feed.problem}
  <EmptyState title={t.history_load_failed()} text={feed.problem} icon={IconName.ALERT} />
{:else if shown.length === 0 && technical}
  <EmptyState text={t.history_empty()} />
{:else if shown.length === 0}
  <!-- ! What the page fills with, and where a problem to report is told in full: in the empty
  state only, as a filled list would push it out of sight. Its tab is a link that opens it. -->
  <div class="flex flex-col gap-3" data-history-empty>
    <EmptyState title={t.history_empty()} text={t.history_empty_text()} icon={IconName.HISTORY} />
    <Notice
      tone={NoticeTone.TIP}
      text={t.history_empty_tip({ tab: linkMarker(0), export: strong(t.journal_export()) })}
      links={[
        {
          label: t.journal_tab_technical(),
          open: () => showTab(JOURNAL_TAB_PARAM, JournalTab.TECHNICAL),
        },
      ]}
    />
  </div>
{:else}
  <div class="@container" bind:clientWidth={room}>
    {#if tableFits}
      <Table class="text-hint" bind:ref={table}>
        {@render head()}
        <TableBody>
          {#each shown as entry (entry.key)}
            {#if entry.kind === JournalEntryKind.EVENT}
              <HistoryEvent event={entry.event} {showAccount} wide={true} />
            {:else}
              <TechnicalRow {entry} {showAccount} wide={true} />
            {/if}
          {/each}
          {#if feed.loadingMore}{@render skeleton(HISTORY_MORE_SKELETON_ROWS)}{/if}
        </TableBody>
      </Table>
    {:else}
      <!-- ! Narrower than the table's columns, it would scroll sideways or cut its badges: one card per event. -->
      <ul class="flex flex-col divide-y text-hint">
        {#each shown as entry (entry.key)}
          {#if entry.kind === JournalEntryKind.EVENT}
            <HistoryEvent event={entry.event} {showAccount} wide={false} />
          {:else}
            <TechnicalRow {entry} {showAccount} wide={false} />
          {/if}
        {/each}
        {#if feed.loadingMore}{@render cardSkeleton(HISTORY_MORE_SKELETON_ROWS)}{/if}
      </ul>
    {/if}
  </div>
  <LoadMoreSentinel
    label={t.history_load_more()}
    busy={feed.loadingMore}
    more={feed.hasMore}
    onmore={feed.loadMore}
  />
{/if}
