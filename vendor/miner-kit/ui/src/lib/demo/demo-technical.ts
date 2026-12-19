import type { LogLineType } from "../bindings/LogLineType";
import type { LogsQueryType } from "../bindings/LogsQueryType";
import type { LogsResponseType } from "../bindings/LogsResponseType";
import type { RequestEntryType } from "../bindings/RequestEntryType";
import type { RequestKind } from "../bindings/RequestKind";
import { RequestOutcome } from "../bindings/RequestOutcome";
import type { RequestsQueryType } from "../bindings/RequestsQueryType";
import type { RequestsResponseType } from "../bindings/RequestsResponseType";

// ! The core's filters, so the demo's Journal answers its account, level and source filters the same way.
export const demoLogsPage = (
  lines: LogLineType[],
  query: LogsQueryType,
  accounts: { id: string; login: string }[],
): LogsResponseType => {
  const logins = query.account_ids?.map(
    (id) => accounts.find((account) => account.id === id)?.login,
  );

  return {
    lines: lines.filter(
      (line) =>
        (!query.levels || query.levels.includes(line.level)) &&
        (!logins || logins.some((login) => login !== undefined && login === line.account)),
    ),
  };
};

export const demoRequestsPage = (
  requests: RequestEntryType<RequestKind>[],
  query: RequestsQueryType,
): RequestsResponseType => ({
  requests: requests.filter(
    (request) =>
      (!query.account_ids ||
        (request.account_id !== undefined && query.account_ids.includes(request.account_id))) &&
      (!query.kinds || query.kinds.includes(request.kind)) &&
      (!query.errors_only || request.outcome !== RequestOutcome.OK),
  ),
});
