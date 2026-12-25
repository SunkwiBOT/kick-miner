<script lang="ts">
  import type { ErrorApiMessage } from "../../lib/bindings/ErrorApiMessage";
  import { describeCode, isLogged } from "../../lib/errors/errors.utils";
  import { IconName } from "../../lib/icons.constants";
  import EmptyState from "./EmptyState.svelte";
  import ErrorLogsLink from "./ErrorLogsLink.svelte";
  import RetryButton from "./RetryButton.svelte";

  type FailedStatePropsType = { title: string; code: ErrorApiMessage; onretry: () => unknown };

  let { title, code, onretry }: FailedStatePropsType = $props();
</script>

<EmptyState {title} text={describeCode(code)} icon={IconName.ALERT}>
  {#snippet action()}
    <span class="flex flex-wrap items-center justify-center gap-x-3 gap-y-2 text-hint">
      <RetryButton onclick={onretry} />
      {#if isLogged(code)}<ErrorLogsLink accountId={null} />{/if}
    </span>
  {/snippet}
</EmptyState>
