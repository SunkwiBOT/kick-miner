<script lang="ts">
  import { accountName } from "../../lib/accounts/account-name";
  import { Checkbox } from "$lib/components/ui/checkbox";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { homeSelection, toggleHomeSelected } from "../../lib/state/home-selection.svelte";
  import GripArrows from "../ui/GripArrows.svelte";
  import type { Sortable } from "../ui/sortable.svelte";

  // ! An account's box above its grip and arrows, before its picture, in the list and on a card.
  type AccountPickGripPropsType = {
    account: AccountSnapshotType;
    index: number;
    sortable: Sortable<AccountSnapshotType>;
  };

  let { account, index, sortable }: AccountPickGripPropsType = $props();
</script>

<span class="flex shrink-0 flex-col items-center gap-1.5" data-home-edit={account.id}>
  <Checkbox
    checked={homeSelection.ids.includes(account.id)}
    aria-label={t.home_select_account({ account: accountName(account) })}
    onCheckedChange={() => toggleHomeSelected(account.id)}
  />
  <GripArrows
    {sortable}
    {index}
    id={account.id}
    upLabel={t.common_up()}
    downLabel={t.common_down()}
  />
</span>
