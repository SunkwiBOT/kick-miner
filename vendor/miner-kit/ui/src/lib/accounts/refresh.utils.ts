import { CommandName } from "../bindings/CommandName";
import { livelier, onActivityChange } from "../state/activity.svelte";
import { refresh, run } from "../state/session";

let waiting: (() => void) | null = null;

// ! The core answers once the lists are read; the snapshot is read right after so their time shows before the spinner stops.
export const refreshInventory = async (accountId: string): Promise<void> => {
  if (await run({ command: CommandName.REFRESH_INVENTORY, account_id: accountId })) {
    await refresh();
  }
};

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
