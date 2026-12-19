import { navigate } from "../state/router";
import { Page } from "../state/state.constants";

// ! « Add a channel » asked from another page (an idle slot's tip): the Points page opens its add
// dialog on arrival, once.
const request = $state<{ accountId: string | null }>({ accountId: null });

export const requestAddChannel = (accountId: string): void => {
  request.accountId = accountId;
  navigate(Page.ACCOUNT_POINTS, accountId);
};

export const takeAddChannelRequest = (accountId: string): boolean => {
  if (request.accountId !== accountId) {
    return false;
  }

  request.accountId = null;

  return true;
};
