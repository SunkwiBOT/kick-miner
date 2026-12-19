<script lang="ts">
  import type { SnapshotType } from "../../lib/bindings/SnapshotType";
  import { accountFilter, queryAccountIds } from "../../lib/accounts/account-filter.utils";
  import { openFilter } from "../../lib/state/router";
  import { Card } from "$lib/components/ui/card";
  import AccountFilter from "../ui/AccountFilter.svelte";
  import HistoryList from "../HistoryList.svelte";
  import PageBody from "../ui/PageBody.svelte";

  type HistoryPropsType = { snapshot: SnapshotType };

  let { snapshot }: HistoryPropsType = $props();

  const accountIds = $derived(
    openFilter(
      accountFilter(snapshot.accounts),
      snapshot.accounts.map((a) => a.id),
    ),
  );
  const queryIds = $derived(queryAccountIds(accountIds, snapshot.accounts.length));
</script>

<PageBody>
  <Card class="px-5 py-4">
    <HistoryList accountIds={queryIds} showAccount={accountIds.length !== 1}>
      {#snippet lead()}
        <AccountFilter accounts={snapshot.accounts} values={accountIds} />
      {/snippet}
    </HistoryList>
  </Card>
</PageBody>
