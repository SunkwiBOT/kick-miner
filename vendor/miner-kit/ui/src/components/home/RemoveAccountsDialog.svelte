<script lang="ts">
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { number, peopleMarkers } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { run } from "../../lib/state/session";
  import { ToastKind } from "../../lib/state/state.constants";
  import { toast } from "../../lib/state/toasts";
  import { strong, type TextPersonType } from "../../lib/text.utils";
  import { accountRemoval } from "../../platform/accounts";
  import ConfirmDialog from "../ui/ConfirmDialog.svelte";
  import Setting from "../ui/Setting.svelte";
  import { ButtonVariant } from "../ui/button.constants";

  // ! The accounts chosen on the Home, removed together after one confirmation; a token the
  // platform lets the app revoke asks first, as removing one account does.
  type RemoveAccountsDialogPropsType = {
    open: boolean;
    accounts: AccountSnapshotType[];
    onclose: () => void;
    onremoved: () => void;
  };

  let { open, accounts, onclose, onremoved }: RemoveAccountsDialogPropsType = $props();

  let removing = $state(false);
  let revoke = $state(true);

  const single = $derived(accounts.length === 1);
  const revocable = $derived(accounts.some(accountRemoval.revocable));
  const people = $derived<TextPersonType[]>(
    accounts.map((a) => ({ name: a.display_name, avatar: a.avatar_url, channel: null })),
  );

  const remove = async (): Promise<void> => {
    removing = true;

    const done = await Promise.all(accounts.map((a) => run(accountRemoval.command(a, revoke))));
    const removed = people.filter((_, index) => done[index]);

    removing = false;
    revoke = true;

    if (removed.length > 0) {
      toast(ToastKind.SUCCESS, t.accounts_removed_title(), {
        description: t.accounts_removed_detail({
          count: removed.length,
          formattedCount: strong(number(removed.length)),
          account: peopleMarkers(0, removed.length),
        }),
        people: removed,
      });
      onremoved();
    }

    onclose();
  };
</script>

{#snippet revokeLead()}
  {#if revocable && accountRemoval.revokeLabel}
    <Setting
      title={accountRemoval.revokeLabel(accounts.length)}
      checked={revoke}
      disabled={removing}
      onchange={(value) => (revoke = value)}
    />
  {/if}
{/snippet}

<ConfirmDialog
  {open}
  title={single ? t.accounts_remove_title() : t.accounts_remove_many_title()}
  text={accountRemoval.text(accounts)}
  {people}
  confirmLabel={t.common_remove()}
  busyLabel={t.common_removing()}
  confirmIcon={IconName.TRASH}
  confirmVariant={ButtonVariant.DANGER}
  busy={removing}
  extra={revokeLead}
  onconfirm={remove}
  oncancel={onclose}
/>
