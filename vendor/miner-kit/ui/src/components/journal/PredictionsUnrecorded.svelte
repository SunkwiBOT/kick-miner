<script lang="ts">
  import { recordPredictions } from "../../lib/accounts/prediction-history";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { peopleMarkers } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { AccountSettingRow, AccountSettingsSection } from "../../lib/state/routes.constants";
  import { openSetting } from "../../lib/state/section-spy.svelte";
  import { Page } from "../../lib/state/state.constants";
  import { accountPerson, linkMarker } from "../../lib/text.utils";
  import Notice from "../ui/Notice.svelte";
  import TurnOnButton from "../ui/TurnOnButton.svelte";
  import { NoticeTone } from "../ui/ui.constants";

  // ! Under « Every prediction »: the accounts shown whose predictions are not recorded, so not
  // listed. The switch stays the user's: recording costs each app something of its own.
  type PredictionsUnrecordedPropsType = { accounts: AccountSnapshotType[] };

  let { accounts }: PredictionsUnrecordedPropsType = $props();

  const named = $derived(
    accounts.filter((account) => !account.settings.channel_points.prediction_history),
  );
</script>

{#if named.length > 0}
  <Notice
    tone={NoticeTone.INFO}
    text={`${t.predictions_history_off_for({
      count: named.length,
      setting: linkMarker(0),
      accounts: peopleMarkers(0, named.length),
    })} ${t.journal_predictions_cost()}`}
    links={[
      {
        label: t.account_points_prediction_history(),
        open: () =>
          openSetting(
            Page.ACCOUNT_SETTINGS,
            AccountSettingsSection.POINTS,
            AccountSettingRow.PREDICTION_HISTORY,
            named[0].id,
          ),
      },
    ]}
    people={named.map(accountPerson)}
  >
    {#snippet actions()}
      <TurnOnButton onclick={() => void recordPredictions(named)} />
    {/snippet}
  </Notice>
{/if}
