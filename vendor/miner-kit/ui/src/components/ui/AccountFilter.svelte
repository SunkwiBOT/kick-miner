<script lang="ts">
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { accountFilter, accountOptions } from "../../lib/accounts/account-filter.utils";
  import { showFilter } from "../../lib/state/router";
  import { strong } from "../../lib/text.utils";
  import Filter from "./Filter.svelte";
  import MultiSelect from "./MultiSelect.svelte";
  import { MenuAlign } from "./menu.constants";

  type AccountFilterPropsType = { accounts: AccountSnapshotType[]; values: string[] };

  let { accounts, values }: AccountFilterPropsType = $props();

  const options = $derived(accountOptions(accounts));
</script>

<Filter>
  <MultiSelect
    {values}
    {options}
    label={t.common_account()}
    allLabel={t.common_accounts_all()}
    noneLabel={t.common_accounts_none()}
    countLabel={(count) => t.common_accounts_count({ accountCount: strong(count) })}
    align={MenuAlign.LEFT}
    searchable={true}
    onchange={(next) =>
      showFilter(
        accountFilter(accounts),
        accounts.map((a) => a.id),
        next,
      )}
  />
</Filter>
