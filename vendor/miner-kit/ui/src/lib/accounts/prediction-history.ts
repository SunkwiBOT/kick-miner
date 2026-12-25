import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { t } from "../i18n/i18n.svelte";
import { changeAccounts, chosenSettingSwitched } from "../state/bulk.svelte";

// ! From the notices that name the accounts whose predictions are not recorded: those accounts.
export const recordPredictions = (accounts: AccountSnapshotType[]): Promise<void> =>
  changeAccounts(
    accounts.map((account) => account.id),
    chosenSettingSwitched(t.account_points_prediction_history(), true),
    (settings) => (settings.channel_points.prediction_history = true),
  );
