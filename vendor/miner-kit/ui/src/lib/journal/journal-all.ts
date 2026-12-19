import { fetchHistory, fetchLogs, fetchRequests } from "../api/client";
import { REQUESTS_PAGE_SIZE } from "../requests/requests.constants";
import { nextCursor, type RequestCursorType } from "../requests/requests.utils";
import { coreLimits } from "../state/limits";
import { HISTORY_PAGE_SIZE, TECHNICAL_PAGE_SIZE } from "./journal.constants";
import { eventEntry, type JournalEntryType, lineEntry, requestEntry } from "./journal.utils";

type PageType<ItemType, CursorType> = { items: ItemType[]; next: CursorType | null };

// ! Every page of one source, newest first, up to what a bug report holds.
const allPages = async <ItemType, CursorType>(
  fetchPage: (cursor: CursorType | null) => Promise<PageType<ItemType, CursorType>>,
  max: number,
): Promise<ItemType[]> => {
  const items: ItemType[] = [];
  let cursor: CursorType | null = null;

  do {
    const page = await fetchPage(cursor);

    items.push(...page.items);
    cursor = page.next;
  } while (cursor !== null && items.length < max);

  return items.slice(0, max);
};

// ! Every event the miner still keeps, whatever the list's filters: the accounts alone narrow
// them, on an account's own Journal.
export const fetchAllEvents = async (
  accountIds: string[] | undefined,
): Promise<JournalEntryType[]> => {
  const events = await allPages(async (before: number | null) => {
    const page = await fetchHistory({
      account_ids: accountIds,
      before_id: before ?? undefined,
      limit: HISTORY_PAGE_SIZE,
    });

    return { items: page.events, next: page.next_before_id ?? null };
  }, coreLimits().report_lines_max);

  return events.map(eventEntry);
};

// ! Every technical line and request the miner still keeps, whatever the list's filters: the
// accounts alone narrow them, on an account's own Journal.
export const fetchAllTechnical = async (
  accountIds: string[] | undefined,
): Promise<JournalEntryType[]> => {
  const max = coreLimits().report_lines_max;
  const [lines, requests] = await Promise.all([
    allPages<ReturnType<typeof lineEntry>, number>(async (before) => {
      const page = await fetchLogs({
        account_ids: accountIds,
        before_id: before ?? undefined,
        limit: TECHNICAL_PAGE_SIZE,
      });

      return { items: page.lines.map(lineEntry), next: page.next_before_id ?? null };
    }, max),
    allPages<ReturnType<typeof requestEntry>, RequestCursorType>(async (from) => {
      const page = await fetchRequests({
        account_ids: accountIds,
        ...from,
        limit: REQUESTS_PAGE_SIZE,
      });

      return { items: page.requests.map(requestEntry), next: nextCursor(page) };
    }, max),
  ]);

  return [...lines, ...requests].sort((a, b) => b.ms - a.ms);
};
