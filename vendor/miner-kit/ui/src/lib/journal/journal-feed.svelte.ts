import { untrack } from "svelte";

import { fetchHistory, fetchHistoryPredictions, fetchLogs, fetchRequests } from "../api/client";
import type { ErrorApiMessage } from "../bindings/ErrorApiMessage";
import type { HistoryPredictionsQueryType } from "../bindings/HistoryPredictionsQueryType";
import type { HistoryQueryType } from "../bindings/HistoryQueryType";
import type { JournalPredictionCursorType } from "../bindings/JournalPredictionCursorType";
import type { JournalPredictionType } from "../bindings/JournalPredictionType";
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
import {
  HISTORY_PAGE_SIZE,
  PREDICTIONS_REFRESH_MS,
  TECHNICAL_PAGE_SIZE,
  TECHNICAL_REFRESH_MS,
} from "./journal.constants";
import {
  eventEntry,
  type JournalEntryType,
  type JournalRequestType,
  type JournalSourceType,
  lineEntry,
  mergeEntries,
  predictionEntry,
  requestEntry,
  sourceHorizon,
  withoutToldSkips,
} from "./journal.utils";

// ! The server knows "errors only" but not its opposite: a page asked for its successful requests
// alone drops the failed ones itself.
export type RequestsAskType = { query: RequestsQueryType; succeededOnly: boolean };

// ! `null` leaves a source out: its filters keep nothing, or the technical logs are hidden.
export type JournalQueriesType = {
  events: () => HistoryQueryType | null;
  predictions: () => HistoryPredictionsQueryType | null;
  lines: () => LogsQueryType | null;
  requests: () => RequestsAskType | null;
};

type FeedType = {
  items: unknown[];
  loading: boolean;
  loadingMore: boolean;
  problem: ErrorApiMessage | null;
  hasMore: boolean;
  refresh: () => Promise<void>;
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

  #predictions = new PagedFeed<
    HistoryPredictionsQueryType,
    JournalPredictionType,
    JournalPredictionCursorType
  >({
    fetch: async (query, before) => {
      const page = await fetchHistoryPredictions({
        ...query,
        ...before,
        limit: HISTORY_PAGE_SIZE,
      });

      return { items: page.predictions, next: page.next ?? null };
    },
    isOlder: (prediction, oldest) => {
      const after = Date.parse(prediction.ended_at) - Date.parse(oldest.ended_at);

      return after < 0 || (after === 0 && prediction.row < oldest.row);
    },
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

    if (this.#queries.predictions()) {
      const feed = this.#predictions;

      sources.push({ feed, entries: feed.items.map(predictionEntry), more: feed.hasMore });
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

  readonly entries: JournalEntryType[] = $derived(withoutToldSkips(mergeEntries(this.#sources)));
  readonly events: MinerEventType[] = $derived(this.#events.items);
  readonly loading = $derived(
    this.entries.length === 0 && this.#sources.some((source) => source.feed.loading),
  );
  readonly loadingMore = $derived(this.#sources.some((source) => source.feed.loadingMore));
  readonly hasMore = $derived(this.#sources.some((source) => source.feed.hasMore));
  // ! Why a source that has nothing to show has nothing, the others shown or not. A refresh that
  // fails over rows already read is a passing failure: the next one comes by itself.
  readonly problem = $derived(
    this.#sources.find(({ feed }) => feed.problem && feed.items.length === 0)?.feed.problem ?? null,
  );

  constructor(queries: JournalQueriesType) {
    this.#queries = queries;

    // ! Keyed on the queries' text: a snapshot that rebuilds the same filters asks for nothing.
    const eventsKey = $derived(JSON.stringify(queries.events()));
    const predictionsKey = $derived(JSON.stringify(queries.predictions()));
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
      const key = predictionsKey;
      const query = untrack(queries.predictions);

      if (query) {
        void this.#predictions.show(query, key);
      }
    });

    // ! No event tells the end of a prediction without a bet: it is read again now and then.
    const listening = $derived(queries.predictions() !== null);

    $effect(() => {
      if (listening) {
        return startActivityTimer(
          PREDICTIONS_REFRESH_MS,
          () => untrack(() => void this.#predictions.refresh()),
          ActivityPace.REFRESH,
        );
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

  retry = (): void => {
    for (const { feed } of this.#sources) {
      if (feed.problem) {
        void feed.refresh();
      }
    }
  };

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
