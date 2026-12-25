<script lang="ts">
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { refreshInventory } from "../../lib/accounts/refresh.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { ticker } from "../../lib/state/ticker.svelte";
  import { strong, type TextLinkType } from "../../lib/text.utils";
  import { relativeTime } from "../../lib/time/time.utils";
  import PageHeader from "../ui/PageHeader.svelte";
  import RefreshButton from "../ui/RefreshButton.svelte";
  import RichText from "../ui/RichText.svelte";

  type AccountListHeaderPropsType = {
    account: AccountSnapshotType;
    readAt: string | undefined;
    intro?: string;
    introLinks?: TextLinkType[];
  };

  let { account, readAt, intro, introLinks }: AccountListHeaderPropsType = $props();

  // ! The core's clock may run ahead of this browser's: a read already done never reads as to come.
  const readAgo = $derived(
    readAt ? relativeTime(readAt, Math.max(ticker.now, Date.parse(readAt))) : "",
  );
</script>

{#snippet readTime()}
  <span data-list-read-at>
    <RichText text={t.account_list_refreshed({ refreshedTime: strong(readAgo) })} />
  </span>
{/snippet}

<PageHeader {intro} {introLinks} meta={readAt ? readTime : undefined}>
  {#snippet actions()}<RefreshButton
      label={t.common_refresh()}
      nextRefreshAt={account.next_inventory_refresh_at}
      onrefresh={() => refreshInventory(account.id)}
    />{/snippet}
</PageHeader>
