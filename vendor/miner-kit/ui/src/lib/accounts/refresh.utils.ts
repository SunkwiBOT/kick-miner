import { CommandName } from "../bindings/CommandName";
import { livelier, onActivityChange } from "../state/activity.svelte";
import { run } from "../state/session";

let waiting: (() => void) | null = null;

// ! The platform says nothing when a game account gets linked: the account is read again once, as soon as the viewer comes back.
export const refreshWhenBack = (accountId: string): void => {
  waiting?.();

  const stop = onActivityChange((state, previous) => {
    if (livelier(state, previous)) {
      waiting?.();
      void run({ command: CommandName.REFRESH_ACCOUNT, account_id: accountId });
    }
  });

  waiting = () => {
    stop();
    waiting = null;
  };
};
