<script lang="ts">
  import { accountName } from "../../lib/accounts/account-name";
  import { farmsPoints } from "../../lib/accounts/farm-switches";
  import { recordPredictions } from "../../lib/accounts/prediction-history";
  import { NoticeKey } from "../../lib/bindings/NoticeKey";
  import { peopleMarkers } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { noticeDismissed } from "../../lib/notices/notices.svelte";
  import { AccountSettingRow, AccountSettingsSection } from "../../lib/state/routes.constants";
  import { openSetting } from "../../lib/state/section-spy.svelte";
  import { Page } from "../../lib/state/state.constants";
  import { linkMarker, type TextLinkType, type TextPersonType } from "../../lib/text.utils";
  import DismissibleNotice from "../ui/DismissibleNotice.svelte";
  import TurnOnButton from "../ui/TurnOnButton.svelte";
  import { NoticeTone } from "../ui/ui.constants";
  import type { StatsActionPropsType } from "./stats.types";

  // ! Above the page for an account that bets with its history off: each of its new predictions
  // is lost, whether or not the user ever opens the export menu. An account that never bets has
  // nothing to lose. Its button turns the history on for the accounts it names; the setting's name is
  // the link, to the first one's switch. Closed, it names only the accounts it was not closed for, its
  // « ? » in the page header once closed for all of them.
  let { accounts, help = false }: StatsActionPropsType = $props();

  const notRecording = $derived(
    accounts.filter(
      (account) =>
        !account.settings.channel_points.prediction_history &&
        farmsPoints(account.settings) &&
        account.settings.channel_points.streamers.some(
          (streamer) => streamer.enabled && streamer.predictions.enabled,
        ),
    ),
  );
  const open = $derived(
    notRecording.filter((account) => !noticeDismissed(account, NoticeKey.PREDICTION_HISTORY)),
  );
  const named = $derived(open.length > 0 ? open : notRecording);
  const links = $derived<TextLinkType[]>([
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
  ]);
  const people = $derived<TextPersonType[]>(
    named.map((account) => ({
      name: accountName(account),
      avatar: account.avatar_url,
      channel: null,
    })),
  );
</script>

{#if named.length > 0}
  <DismissibleNotice
    accounts={named}
    notice={NoticeKey.PREDICTION_HISTORY}
    tone={NoticeTone.WARNING}
    label={t.account_points_prediction_history()}
    text={t.predictions_history_off_for({
      count: named.length,
      setting: linkMarker(0),
      accounts: peopleMarkers(0, named.length),
    })}
    {links}
    {people}
    {help}
  >
    {#snippet actions()}
      <TurnOnButton onclick={() => void recordPredictions(named)} />
    {/snippet}
  </DismissibleNotice>
{/if}
