import { PLATFORM_FAILING, PLATFORM_REFUSING } from "../../platform/errors";
import { DATA_HOST } from "../../platform/platform.constants";
import { AccountRead } from "../bindings/AccountRead";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { ErrorApiMessage } from "../bindings/ErrorApiMessage";
import type { FailingReadType } from "../bindings/FailingReadType";
import { describeCode } from "../errors/errors.utils";
import { t } from "../i18n/i18n.svelte";
import {
  AccountSettingsSection,
  AppSettingRow,
  AppSettingsSection,
} from "../state/routes.constants";
import { openSetting, openSettingsSection } from "../state/section-spy.svelte";
import { Page } from "../state/state.constants";
import { code, strong } from "../text.utils";
import { formatClock, formatDate, formatShortDateTime } from "../time/time.utils";

// ! `title`: what fails, for a read of the account. `openProxy`: the proxy setting, where another
// one solves the problem.
export type AccountProblemViewType = {
  title: string | null;
  text: string;
  openProxy: (() => void) | null;
};

type ProblemAccountType = Pick<
  AccountSnapshotType,
  "failing_read" | "id" | "inventory_read_at" | "settings" | "slots"
>;

const openAccountProxy = (accountId: string): void =>
  openSettingsSection(Page.ACCOUNT_SETTINGS, AccountSettingsSection.PROXY, accountId);

const openDefaultProxy = (): void =>
  openSetting(Page.SETTINGS, AppSettingsSection.SECURITY, AppSettingRow.DEFAULT_PROXY);

const READ_TITLES: Record<AccountRead, () => string> = {
  [AccountRead.SESSION]: () => t.account_problem_session(),
  [AccountRead.INVENTORY]: () => t.account_problem_inventory(),
  [AccountRead.CHANNELS]: () => t.account_problem_channels(),
};

// ! Why the platform itself does not give a read; any other problem is on the way to it.
const READ_CAUSES: Partial<
  Record<ErrorApiMessage, { cause: (since: string) => string; ending: () => string }>
> = {
  [PLATFORM_FAILING]: {
    cause: (since) => t.account_problem_failing({ since: strong(since) }),
    ending: () => t.account_problem_nothing_to_do(),
  },
  [PLATFORM_REFUSING]: {
    cause: (since) => t.account_problem_refusing({ since: strong(since) }),
    ending: () => t.account_problem_if_it_lasts(),
  },
  [ErrorApiMessage.INVALID_RESPONSE]: {
    cause: (since) => t.account_problem_unreadable({ since: strong(since) }),
    ending: () => t.account_problem_if_it_lasts(),
  },
};

const formatSince = (since: string, now: number): string =>
  formatDate(since, true) === formatDate(now, true)
    ? formatClock(since)
    : formatShortDateTime(since);

// ! What it changes for the account, and what goes on meanwhile.
const readEffects = (account: ProblemAccountType, read: AccountRead): string[] => {
  const watching = account.slots.length > 0;

  switch (read) {
    case AccountRead.SESSION:
      return watching
        ? [t.account_problem_still_watching(), t.account_problem_session_waits()]
        : [t.account_problem_session_effect()];
    case AccountRead.INVENTORY:
      return [
        ...(watching ? [t.account_problem_still_watching()] : []),
        account.inventory_read_at
          ? t.account_problem_inventory_effect()
          : t.account_problem_inventory_unread(),
      ];
    case AccountRead.CHANNELS:
      return [
        ...(watching ? [t.account_problem_still_watching()] : []),
        t.account_problem_channels_effect(),
      ];
  }
};

const retryText = (failing: FailingReadType): string =>
  t.account_problem_retry({
    lastTry: strong(formatClock(failing.tried_at)),
    nextTry: strong(formatClock(failing.next_try_at)),
  });

// ! A platform out of reach points where to look: the account's own proxy, else the default one
// it falls back on, else the connection itself. One whose data address alone stays silent has a
// problem there or is blocked on the way: nothing here tells which, and another way out solves the
// second.
const reachView = (
  problem: ErrorApiMessage,
  account: ProblemAccountType,
  appProxy: string,
): Pick<AccountProblemViewType, "openProxy" | "text"> => {
  const ownProxy = account.settings.proxy.trim() !== "";
  const defaultProxy = !ownProxy && appProxy.trim() !== "";

  switch (problem) {
    case ErrorApiMessage.NETWORK_ERROR:
      return {
        text: ownProxy
          ? t.account_network_own_proxy()
          : defaultProxy
            ? t.account_network_default_proxy()
            : t.account_network_direct(),
        openProxy: null,
      };
    case ErrorApiMessage.DATA_BLOCKED:
      return {
        text:
          ownProxy || defaultProxy
            ? t.account_data_blocked_proxy({ dataHost: code(DATA_HOST) })
            : describeCode(problem),
        openProxy: defaultProxy ? openDefaultProxy : () => openAccountProxy(account.id),
      };
    default:
      return { text: describeCode(problem), openProxy: null };
  }
};

export const accountProblemView = (
  problem: ErrorApiMessage,
  account: ProblemAccountType,
  appProxy: string,
  now: number,
): AccountProblemViewType => {
  const failing = account.failing_read;
  const why = failing && READ_CAUSES[problem];

  if (why) {
    return {
      title: READ_TITLES[failing.read](),
      text: [
        why.cause(formatSince(failing.since, now)),
        ...readEffects(account, failing.read),
        retryText(failing),
        why.ending(),
      ].join(" "),
      openProxy: null,
    };
  }

  const { text, openProxy } = reachView(problem, account, appProxy);

  return { title: null, text: failing ? `${text} ${retryText(failing)}` : text, openProxy };
};
