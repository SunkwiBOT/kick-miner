<script lang="ts">
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { Card } from "$lib/components/ui/card";
  import HistoryList from "../HistoryList.svelte";
  import PageBody from "../ui/PageBody.svelte";

  type AccountHistoryPropsType = { account: AccountSnapshotType };

  let { account }: AccountHistoryPropsType = $props();
</script>

<PageBody>
  <Card class="px-5 py-4">
    {#key account.id}
      <HistoryList accountIds={[account.id]} showAccount={false} />
    {/key}
  </Card>
</PageBody>
