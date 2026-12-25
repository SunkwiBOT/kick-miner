import { SvelteSet } from "svelte/reactivity";

import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { KEY_STORAGE_SKIPPED_CAMPAIGNS } from "../state/storage.constants";
import { recall, remember } from "../state/storage.utils";
import type { AccountCampaignType } from "./campaign-groups.utils";

const SHOWN = "1";
const HIDDEN = "0";

// ! Whether the queue shows the campaigns it skips, kept on this device for every account.
export const skippedList = $state({ shown: recall(KEY_STORAGE_SKIPPED_CAMPAIGNS) !== HIDDEN });

export const toggleSkipped = (): void => {
  skippedList.shown = !skippedList.shown;
  remember(KEY_STORAGE_SKIPPED_CAMPAIGNS, skippedList.shown ? SHOWN : HIDDEN);
};

// ! The skipped campaigns the user opened, closed again by a reload: by campaign, so that a group
// stays as it was when the queue around it changes.
const opened = new SvelteSet<string>();

const openedKey = (account: AccountSnapshotType, campaignId: string): string =>
  `${account.id}/${campaignId}`;

export const skippedOpen = (account: AccountSnapshotType, campaignId: string): boolean =>
  opened.has(openedKey(account, campaignId));

export const setSkippedOpen = (
  account: AccountSnapshotType,
  entries: readonly AccountCampaignType[],
  open: boolean,
): void => {
  for (const { campaign } of entries) {
    const key = openedKey(account, campaign.id);

    if (open) {
      opened.add(key);
    } else {
      opened.delete(key);
    }
  }
};
