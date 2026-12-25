<script lang="ts">
  import type { AccountAlertType } from "../../lib/accounts/account-alert.types";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import ErrorLogsLink from "../ui/ErrorLogsLink.svelte";
  import Notice from "../ui/Notice.svelte";
  import { NoticeTone } from "../ui/ui.constants";

  type AccountAlertNoticePropsType = { account: AccountSnapshotType; alert: AccountAlertType };

  let { account, alert }: AccountAlertNoticePropsType = $props();
</script>

{#snippet logs()}<ErrorLogsLink accountId={account.id} />{/snippet}

<Notice tone={NoticeTone.DANGER} text={alert.text} after={alert.logged ? logs : undefined} />
