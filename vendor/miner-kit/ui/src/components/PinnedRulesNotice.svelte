<script lang="ts">
  import { openFarmRow } from "../lib/accounts/farm-switches";
  import type { AccountSnapshotType } from "../lib/bindings/AccountSnapshotType";
  import { FarmRowKind } from "../lib/bindings/FarmRowKind";
  import { NoticeKey } from "../lib/bindings/NoticeKey";
  import { number, peopleMarkers } from "../lib/format.utils";
  import { t } from "../lib/i18n/i18n.svelte";
  import { accountPerson, linkMarker, strong } from "../lib/text.utils";
  import DismissibleNotice from "./ui/DismissibleNotice.svelte";
  import { NoticeTone } from "./ui/ui.constants";

  // ! Told once after the update to the accounts whose farming it changes (`pinned_rules`): what
  // « Only my pinned campaigns » now holds for, and the pinned campaigns farmed though their row is
  // off.
  type PinnedRulesNoticePropsType = { accounts: AccountSnapshotType[] };

  let { accounts }: PinnedRulesNoticePropsType = $props();

  const told = $derived(accounts.filter((account) => account.pinned_rules !== undefined));
  const narrowed = $derived(told.filter((account) => account.pinned_rules?.narrowed));
  const farmed = $derived(
    told.reduce((sum, account) => sum + (account.pinned_rules?.farmed ?? 0), 0),
  );

  const text = $derived(
    [
      ...(narrowed.length > 0 ? [t.pinned_notice_narrowed({ setting: linkMarker(0) })] : []),
      ...(farmed > 0 ? [t.pinned_notice_farmed({ count: strong(number(farmed)) })] : []),
      ...(accounts.length > 1 ? [`(${peopleMarkers(0, told.length)})`] : []),
    ].join(" "),
  );
</script>

{#if told.length > 0}
  <DismissibleNotice
    accounts={told}
    notice={NoticeKey.PINNED_RULES}
    tone={NoticeTone.TIP}
    label={t.pinned_notice_title()}
    title={t.pinned_notice_title()}
    {text}
    links={narrowed.length > 0
      ? [
          {
            label: t.farm_pinned_only_campaigns(),
            open: () => openFarmRow(narrowed[0].id, FarmRowKind.LINKED),
          },
        ]
      : []}
    people={accounts.length > 1 ? told.map(accountPerson) : []}
  />
{/if}
