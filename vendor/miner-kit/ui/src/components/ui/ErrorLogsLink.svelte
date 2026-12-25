<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { openErrorLogs } from "../../lib/journal/error-logs";
  import { LinkSize } from "./link.constants";
  import TextLink from "./TextLink.svelte";

  // ! `accountId`: whose logs, the whole app's without one.
  type ErrorLogsLinkPropsType = { accountId: string | null };

  let { accountId }: ErrorLogsLinkPropsType = $props();
</script>

<TextLink
  text={t.error_see_logs()}
  target={{ open: () => openErrorLogs(accountId) }}
  size={LinkSize.SM}
/>
