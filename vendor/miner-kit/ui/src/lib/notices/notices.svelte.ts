import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import { CommandName } from "../bindings/CommandName";
import type { NoticeKey } from "../bindings/NoticeKey";
import { run } from "../state/session";

type NoticeAccountType = { id: string; settings: AccountSettingsType };

// ! Closed here and not yet in the core's snapshot: the notice goes at once, and comes back only
// if the core refuses the close.
const closing: Record<string, NoticeKey[] | undefined> = $state({});

// ! A tip the user closed for this account: it never shows there again, only its « ? » does
// (`NoticeHelp`), whatever brings its reason back.
export const noticeDismissed = (account: NoticeAccountType, notice: NoticeKey): boolean =>
  account.settings.dismissed_notices?.includes(notice) === true ||
  closing[account.id]?.includes(notice) === true;

// ! A notice naming several accounts closes for each of them; an account opened later keeps it.
export const dismissNotice = (accounts: NoticeAccountType[], notice: NoticeKey): void => {
  for (const account of accounts.filter((each) => !noticeDismissed(each, notice))) {
    closing[account.id] = [...(closing[account.id] ?? []), notice];

    void run({ command: CommandName.DISMISS_NOTICE, account_id: account.id, notice }).then(
      (closed) => {
        if (!closed) {
          closing[account.id] = closing[account.id]?.filter((each) => each !== notice);
        }
      },
    );
  }
};
