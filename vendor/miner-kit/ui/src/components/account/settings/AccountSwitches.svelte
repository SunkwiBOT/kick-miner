<script lang="ts">
  import { untrack } from "svelte";

  import type { AccountSwitchType } from "../../../lib/accounts/account-switches";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import { editsOf } from "../../../lib/state/edits.svelte";
  import { Page } from "../../../lib/state/state.constants";
  import Setting from "../../ui/Setting.svelte";
  import SwitchedPart from "../../ui/SwitchedPart.svelte";

  // ! On/off settings of an account on its settings page, each one row the page's save bar follows.
  type AccountSwitchesPropsType = {
    account: AccountSnapshotType;
    switches: readonly AccountSwitchType[];
    rowClass?: string;
  };

  let { account, switches, rowClass }: AccountSwitchesPropsType = $props();

  const edits = editsOf(
    untrack(() => account.id),
    Page.ACCOUNT_SETTINGS,
  );
  const shown = $derived(edits.applied(account.settings));
</script>

{#each switches as item (item.key)}
  <div class={rowClass} data-setting-row={item.key} data-spotlight-item>
    <SwitchedPart on={item.under?.(shown) ?? true}>
      <Setting
        title={item.title()}
        description={item.hint()}
        descriptionLinks={item.links?.(account.id)}
        checked={item.on(shown)}
        disabled={false}
        onchange={(value) => edits.set(item.field, (settings) => item.set(settings, value))}
      />
    </SwitchedPart>
  </div>
{/each}
