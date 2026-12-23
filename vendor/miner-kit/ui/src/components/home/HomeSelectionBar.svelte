<script lang="ts">
  import { PauseScope } from "../../lib/accounts/account-state.constants";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { number } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { homeSelection, setHomeSelected } from "../../lib/state/home-selection.svelte";
  import { strong } from "../../lib/text.utils";
  import PauseControl from "../ui/PauseControl.svelte";
  import SelectionBar from "../ui/SelectionBar.svelte";
  import { MenuAlign } from "../ui/menu.constants";
  import { liveSelection } from "../ui/selection.utils";
  import BulkMenu from "./BulkMenu.svelte";

  // ! « Cancel » puts the accounts back in the order they had when the mode began.
  type HomeSelectionBarPropsType = {
    accounts: AccountSnapshotType[];
    oncancel: () => void;
    ondone: () => void;
  };

  let { accounts, oncancel, ondone }: HomeSelectionBarPropsType = $props();

  const chosen = $derived(accounts.filter((a) => homeSelection.ids.includes(a.id)));
  const none = $derived(chosen.length === 0);
</script>

<SelectionBar
  chosen={chosen.length}
  total={accounts.length}
  count={liveSelection(chosen.length, accounts.length, t.home_selected_none(), (count) =>
    t.home_selected_count({ count, formattedCount: strong(number(count)) }),
  )}
  onall={(all) => setHomeSelected(all ? accounts.map((a) => a.id) : [])}
  {oncancel}
  {ondone}
  data-home-selection-bar
>
  {#snippet actions()}
    <PauseControl
      accounts={chosen}
      scope={PauseScope.ACCOUNT}
      align={MenuAlign.LEFT}
      disabled={none}
    />
    <BulkMenu accounts={chosen} disabled={none} onremoved={() => setHomeSelected([])} />
  {/snippet}
</SelectionBar>
