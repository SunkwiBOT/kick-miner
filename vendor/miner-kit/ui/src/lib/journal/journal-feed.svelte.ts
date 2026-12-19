import { untrack } from "svelte";

import { fetchHistory, fetchLogs, fetchRequests } from "../api/client";
import type { HistoryQueryType } from "../bindings/HistoryQueryType";
import type { LogLineType } from "../bindings/LogLineType";
import type { LogsQueryType } from "../bindings/LogsQueryType";
import type { MinerEventType } from "../bindings/MinerEventType";
import { RequestOutcome } from "../bindings/RequestOutcome";
import type { RequestsQueryType } from "../bindings/RequestsQueryType";
import { PagedFeed } from "../feed/feed.svelte";
import { REQUESTS_PAGE_SIZE } from "../requests/requests.constants";
import { isOlder, nextCursor, type RequestCursorType } from "../requests/requests.utils";
import { ActivityPace, startActivityTimer } from "../state/activity.svelte";
import { app } from "../state/app.svelte";
import { HISTORY_PAGE_SIZE, TECHNICAL_PAGE_SIZE, TECHNICAL_REFRESH_MS } from "./journal.constants";
import {
  eventEntry,
  type JournalEntryType,
  type JournalRequestType,
  type JournalSourceType,
  lineEntry,
  mergeEntries,
  requestEntry,
  sourceHorizon,
} from "./journal.utils";

// ! The server knows "errors only" but not its opposite: a page asked for its successful requests
// alone drops the failed ones itself.
export type RequestsAskType = { query: RequestsQueryType; succeededOnly: boolean };

// ! `null` leaves a source out: its filters keep nothing, or the technical logs are hidden.
export type JournalQueriesType = {
  events: () => HistoryQueryType | null;
  lines: () => LogsQueryType | null;
  requests: () => RequestsAskType | null;
};

type FeedType = {
  items: unknown[];
  loading: boolean;
  loadingMore: boolean;
  problem: string | null;
  hasMore: boolean;
  loadMore: () => Promise<void>;
};

type ActiveSourceType = JournalSourceType & { feed: FeedType };

export class JournalFeed {
  #queries: JournalQueriesType;

  #events = new PagedFeed<HistoryQueryType, MinerEventType, number>({
    fetch: async (query, before) => {
      const page = await fetchHistory({
        ...query,
        before_id: before ?? undefined,
        limit: HISTORY_PAGE_SIZE,
      });

      return { items: page.events, next: page.next_before_id ?? null };
    },
    isOlder: (event, oldest) => event.id < oldest.id,
  });

  #lines = new PagedFeed<LogsQueryType, LogLineType, number>({
    fetch: async (query, before) => {
      const page = await fetchLogs({
        ...query,
        before_id: before ?? undefined,
        limit: TECHNICAL_PAGE_SIZE,
      });

      return { items: [...page.lines].reverse(), next: page.next_before_id ?? null };
    },
    isOlder: (line, oldest) => line.id < oldest.id,
  });

  #requests = new PagedFeed<RequestsAskType, JournalRequestType, RequestCursorType>({
    fetch: async (ask, from) => {
      const page = await fetchRequests({ ...ask.query, ...from, limit: REQUESTS_PAGE_SIZE });

      return {
        items: ask.succeededOnly
          ? page.requests.filter((request) => request.outcome === RequestOutcome.OK)
          : page.requests,
        next: nextCursor(page),
      };
    },
    isOlder,
  });

  readonly #sources: ActiveSourceType[] = $derived.by(() => {
    const sources: ActiveSourceType[] = [];

    if (this.#queries.events()) {
      const feed = this.#events;

      sources.push({ feed, entries: feed.items.map(eventEntry), more: feed.hasMore });
    }

    if (this.#queries.lines()) {
      const feed = this.#lines;

      sources.push({ feed, entries: feed.items.map(lineEntry), more: feed.hasMore });
    }

    if (this.#queries.requests()) {
      const feed = this.#requests;

      sources.push({ feed, entries: feed.items.map(requestEntry), more: feed.hasMore });
    }

    return sources;
  });

  readonly entries: JournalEntryType[] = $derived(mergeEntries(this.#sources));
  readonly events: MinerEventType[] = $derived(this.#events.items);
  readonly loading = $derived(
    this.entries.length === 0 && this.#sources.some((source) => source.feed.loading),
  );
  readonly loadingMore = $derived(this.#sources.some((source) => source.feed.loadingMore));
  readonly hasMore = $derived(this.#sources.some((source) => source.feed.hasMore));
  readonly problem = $derived(
    this.entries.length === 0
      ? (this.#sources.find((source) => source.feed.problem)?.feed.problem ?? null)
      : null,
  );

  constructor(queries: JournalQueriesType) {
    this.#queries = queries;

    // ! Keyed on the queries' text: a snapshot that rebuilds the same filters asks for nothing.
    const eventsKey = $derived(JSON.stringify(queries.events()));
    const linesKey = $derived(JSON.stringify(queries.lines()));
    const requestsKey = $derived(JSON.stringify(queries.requests()));

    $effect(() => {
      const key = eventsKey;
      const query = untrack(queries.events);

      if (query) {
        void this.#events.show(query, key);
      }
    });

    let heard = untrack(() => app.liveEvents);

    // ! An event the socket brings reads the first page again.
    $effect(() => {
      const live = app.liveEvents;

      if (live !== heard) {
        heard = live;
        untrack(() => {
          if (queries.events()) {
            void this.#events.refresh();
          }
        });
      }
    });

    $effect(() => {
      const key = linesKey;
      const query = untrack(queries.lines);

      if (query) {
        void this.#lines.show(query, key);
      }
    });

    $effect(() => {
      const key = requestsKey;
      const ask = untrack(queries.requests);

      if (ask) {
        void this.#requests.show(ask, key);
      }
    });

    const technical = $derived(queries.lines() !== null || queries.requests() !== null);

    $effect(() => {
      if (technical) {
        return startActivityTimer(
          TECHNICAL_REFRESH_MS,
          () =>
            untrack(() => {
              if (queries.lines()) {
                void this.#lines.refresh();
              }

              if (queries.requests()) {
                void this.#requests.refresh();
              }
            }),
          ActivityPace.REFRESH,
        );
      }
    });
  }

  // ! The source that holds the list back: the one whose oldest entry is the newest.
  #holdingBack(): ActiveSourceType | undefined {
    const horizon = sourceHorizon(this.#sources);

    return this.#sources.find(
      (source) =>
        source.more &&
        source.entries.length > 0 &&
        Math.min(...source.entries.map((entry) => entry.ms)) === horizon,
    );
  }

  // ! A page all older than another source's oldest entry shows nothing yet: the next one is read
  // at once, so the list never waits on a "load more" that added no row.
  loadMore = async (): Promise<void> => {
    const shown = this.entries.length;

    for (let source = this.#holdingBack(); source; source = this.#holdingBack()) {
      const read = source.feed.items.length;

      await source.feed.loadMore();

      if (this.entries.length > shown || source.feed.items.length === read) {
        return;
      }
    }
  };
}
