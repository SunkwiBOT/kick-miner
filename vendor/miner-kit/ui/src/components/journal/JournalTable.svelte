<script lang="ts">
  import { untrack } from "svelte";
  import { Skeleton } from "$lib/components/ui/skeleton";
  import {
    Table,
    TableBody,
    TableCell,
    TableHead,
    TableHeader,
    TableRow,
  } from "$lib/components/ui/table";
  import { ensureChannels } from "../../lib/channels/channels.svelte";
  import { unnamedChannels } from "../../lib/events/shown.svelte";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { JournalEntryKind } from "../../lib/journal/journal.constants";
  import type { JournalEntryType } from "../../lib/journal/journal.utils";
  import HistoryEvent from "../HistoryEvent.svelte";
  import {
    HISTORY_EVENT_MIN_WIDTH_PX,
    HISTORY_MORE_SKELETON_ROWS,
    HISTORY_SKELETON_ROWS,
  } from "../history.constants";
  import TechnicalRow from "./TechnicalRow.svelte";

  // ! The Journal's table, wherever events are listed (the Journal, « Recent activity » on Home
  // and an account's overview): its columns while they fit, one card per entry once narrower.
  // `loading`: its skeleton in place of the entries; `loadingMore`: a few more under them.
  type JournalTablePropsType = {
    entries: JournalEntryType[];
    showAccount: boolean;
    technical: boolean;
    loading: boolean;
    loadingMore: boolean;
  };

  let { entries, showAccount, technical, loading, loadingMore }: JournalTablePropsType = $props();

  $effect(() => {
    ensureChannels(
      unnamedChannels(
        entries.flatMap((entry) => (entry.kind === JournalEntryKind.EVENT ? [entry.event] : [])),
      ),
    );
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
  const shownKeys = $derived(entries.map((entry) => entry.key).join("\n"));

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

<div class="@container" bind:clientWidth={room} data-journal-table>
  {#if tableFits}
    <Table class="text-hint" bind:ref={table}>
      {@render head()}
      <TableBody>
        {#if loading}
          {@render skeleton(HISTORY_SKELETON_ROWS)}
        {:else}
          {#each entries as entry (entry.key)}
            {#if entry.kind === JournalEntryKind.EVENT}
              <HistoryEvent
                event={entry.event}
                prediction={entry.prediction}
                {showAccount}
                wide={true}
              />
            {:else}
              <TechnicalRow {entry} {showAccount} wide={true} />
            {/if}
          {/each}
          {#if loadingMore}{@render skeleton(HISTORY_MORE_SKELETON_ROWS)}{/if}
        {/if}
      </TableBody>
    </Table>
  {:else}
    <!-- ! Narrower than the table's columns, it would scroll sideways or cut its badges: one card per event. -->
    <ul class="flex flex-col divide-y text-hint">
      {#if loading}
        {@render cardSkeleton(HISTORY_SKELETON_ROWS)}
      {:else}
        {#each entries as entry (entry.key)}
          {#if entry.kind === JournalEntryKind.EVENT}
            <HistoryEvent
              event={entry.event}
              prediction={entry.prediction}
              {showAccount}
              wide={false}
            />
          {:else}
            <TechnicalRow {entry} {showAccount} wide={false} />
          {/if}
        {/each}
        {#if loadingMore}{@render cardSkeleton(HISTORY_MORE_SKELETON_ROWS)}{/if}
      {/if}
    </ul>
  {/if}
</div>
