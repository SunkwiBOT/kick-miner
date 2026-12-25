<script lang="ts">
  import type { Snippet } from "svelte";

  import EmptyState from "./ui/EmptyState.svelte";
  import ErrorLogsLink from "./ui/ErrorLogsLink.svelte";
  import FailedState from "./ui/FailedState.svelte";
  import Notice from "./ui/Notice.svelte";
  import RetryButton from "./ui/RetryButton.svelte";
  import { NoticeTone } from "./ui/ui.constants";
  import { saveJournalFile } from "../lib/api/client";
  import { isTauri } from "../lib/api/tauri";
  import { EventKind } from "../lib/bindings/EventKind";
  import type { JournalPredictionType } from "../lib/bindings/JournalPredictionType";
  import type { MinerEventType } from "../lib/bindings/MinerEventType";
  import { LogLevel } from "../lib/bindings/LogLevel";
  import type { RequestKind } from "../lib/bindings/RequestKind";
  import { knownChannels } from "../lib/channels/channels.svelte";
  import { catalogueCategory } from "../lib/catalogue/categories.utils";
  import { EVENT_ICONS, MINING_TYPE_ALL, MINING_TYPE_PARAM } from "../lib/events/events.constants";
  import {
    EVENT_KIND_LABELS,
    MINING_TYPE_FILTERS,
    KIND_GROUP_LABELS,
  } from "../lib/events/labels.utils";
  import { describeCode, isLogged } from "../lib/errors/errors.utils";
  import { kindGroupsOf } from "../lib/events/events.utils";
  import { shownEvent } from "../lib/events/shown.svelte";
  import { t } from "../lib/i18n/i18n.svelte";
  import { journalView } from "../lib/journal/journal-view.utils";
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
    JOURNAL_PREDICTIONS_PARAM,
    JOURNAL_SOURCE_FILTER,
    JOURNAL_TAB_PARAM,
    JOURNAL_TYPE_FILTER,
    JournalPredictions,
    JournalTab,
  } from "../lib/state/routes.constants";
  import { ToastKind } from "../lib/state/state.constants";
  import { failureToast, toast } from "../lib/state/toasts";
  import { code, linkMarker, richPlainText, strong } from "../lib/text.utils";
  import { timePreferences } from "../lib/time/time.svelte";
  import JournalTable from "./journal/JournalTable.svelte";
  import PredictionsUnrecorded from "./journal/PredictionsUnrecorded.svelte";
  import CopyMenu from "./journal/CopyMenu.svelte";
  import LoadMoreSentinel from "./ui/LoadMoreSentinel.svelte";
  import MultiSelect from "./ui/MultiSelect.svelte";
  import RichText from "./ui/RichText.svelte";
  import Segmented from "./ui/Segmented.svelte";
  import Filter from "./ui/Filter.svelte";
  import FilterBar from "./ui/FilterBar.svelte";
  import { IconName } from "../lib/icons.constants";
  import { MenuAlign } from "./ui/menu.constants";
  import Toggle from "./ui/Toggle.svelte";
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

  // ! A prediction without a bet is a « no bet » event: the filters keep both or neither.
  const predictionsOffered = $derived(!technical && offered.includes(EventKind.PREDICTION_SKIPPED));
  const everyPrediction = $derived(
    predictionsOffered &&
      openTab(
        JOURNAL_PREDICTIONS_PARAM,
        Object.values(JournalPredictions),
        JournalPredictions.OWN,
      ) === JournalPredictions.EVERY,
  );
  const shownAccounts = $derived(
    (app.snapshot?.accounts ?? []).filter((account) => accountIds?.includes(account.id) ?? true),
  );

  const feed = new JournalFeed({
    events: () =>
      technical || eventKinds.length === 0
        ? null
        : {
            account_ids: accountIds,
            category: miningType === MINING_TYPE_ALL ? undefined : miningType,
            kinds: eventKinds.length === offered.length ? undefined : eventKinds,
          },
    predictions: () =>
      everyPrediction && eventKinds.includes(EventKind.PREDICTION_SKIPPED)
        ? { account_ids: accountIds }
        : null,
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

  const eventText = (event: MinerEventType, prediction?: JournalPredictionType): string => {
    const { sentence, detail } = journalView(event, prediction, app.snapshot?.accounts ?? []);
    const [text, ...details] = [sentence, ...detail].map((part) =>
      richPlainText(part.text, part.links, part.people, part.categories),
    );

    return details.length > 0 ? `${text} (${details.join(" · ")})` : text;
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
      failureToast(e);
    } finally {
      exporting = false;
    }
  };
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
      {#if predictionsOffered}
        <label
          class="flex min-h-8 items-center gap-2 text-sm font-medium max-sm:w-full max-sm:justify-between sm:ml-auto"
          data-every-prediction
        >
          {t.journal_every_prediction()}
          <Toggle
            checked={everyPrediction}
            disabled={false}
            label={t.journal_every_prediction()}
            onchange={(every) =>
              showTab(
                JOURNAL_PREDICTIONS_PARAM,
                every ? JournalPredictions.EVERY : JournalPredictions.OWN,
              )}
          />
        </label>
      {/if}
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
                (await fetchAllEvents(showAccount ? undefined : accountIds, everyPrediction)).map(
                  shownEntry,
                )}
          allLabel={technical ? t.journal_copy_all : t.journal_copy_all_activity}
          report={reportOf}
        />
      {/snippet}
    </FilterBar>
    {#if everyPrediction}<PredictionsUnrecorded accounts={shownAccounts} />{/if}
    {#if feed.problem && shown.length > 0}
      {#snippet logs()}<ErrorLogsLink accountId={null} />{/snippet}
      <Notice
        tone={NoticeTone.WARNING}
        text={`${t.history_partly_failed()} ${describeCode(feed.problem)}`}
        after={isLogged(feed.problem) ? logs : undefined}
      >
        {#snippet actions()}<RetryButton onclick={feed.retry} />{/snippet}
      </Notice>
    {/if}
    {#if technical}
      <p class="text-hint text-muted-foreground"><RichText text={t.journal_technical_hint()} /></p>
    {/if}
  </div>
</div>

{#if feed.loading}
  <JournalTable entries={[]} {showAccount} {technical} loading={true} loadingMore={false} />
{:else if feed.problem && shown.length === 0}
  <FailedState title={t.history_load_failed()} code={feed.problem} onretry={feed.retry} />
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
  <JournalTable
    entries={shown}
    {showAccount}
    {technical}
    loading={false}
    loadingMore={feed.loadingMore}
  />
  <LoadMoreSentinel
    label={t.history_load_more()}
    busy={feed.loadingMore}
    more={feed.hasMore}
    onmore={feed.loadMore}
  />
{/if}
