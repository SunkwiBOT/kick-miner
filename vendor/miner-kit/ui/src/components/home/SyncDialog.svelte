<script lang="ts">
  import { accountName } from "../../lib/accounts/account-name";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { number, peopleMarkers } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { siteHost } from "../../lib/site-account/site.utils";
  import { app } from "../../lib/state/app.svelte";
  import { changeAccounts, chosenSettingSwitched } from "../../lib/state/bulk.svelte";
  import { strong } from "../../lib/text.utils";
  import Dialog from "../ui/Dialog.svelte";
  import RichText from "../ui/RichText.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";

  // ! The accounts' own « send the statistics » switch, turned on or off for all of them at once.
  type SyncDialogPropsType = {
    open: boolean;
    accounts: AccountSnapshotType[];
    onclose: () => void;
  };

  let { open, accounts, onclose }: SyncDialogPropsType = $props();

  const synced = $derived(accounts.filter((a) => a.settings.sync_account).length);

  const sync = (on: boolean): void => {
    onclose();
    void changeAccounts(
      accounts.map((a) => a.id),
      chosenSettingSwitched(t.account_sync_account(), on),
      (settings) => (settings.sync_account = on),
    );
  };
</script>

<Dialog
  {open}
  title={t.home_sync_title()}
  wide={false}
  dismissible={true}
  dirty={false}
  busy={false}
  closeLabel={t.common_close()}
  {onclose}
>
  <div class="flex flex-col gap-3 text-hint">
    <p class="text-muted-foreground">
      <RichText
        text={t.home_sync_hint({
          domain: strong(siteHost()),
          minutes: strong(number(app.snapshot?.site_account.sync_minutes ?? 0)),
        })}
      />
    </p>
    <p>
      <RichText
        text={t.home_sync_count({
          account: peopleMarkers(0, accounts.length),
          syncedCount: strong(number(synced)),
          accountCount: strong(number(accounts.length)),
        })}
        people={accounts.map((a) => ({
          name: accountName(a),
          avatar: a.avatar_url,
          channel: null,
        }))}
      />
    </p>
  </div>
  {#snippet footer()}
    <TextButton
      label={t.home_sync_off()}
      icon={IconName.CLOUD_OFF}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={synced === 0}
      onclick={() => sync(false)}
    />
    <TextButton
      label={t.home_sync_on()}
      icon={IconName.REFRESH}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={synced === accounts.length}
      onclick={() => sync(true)}
    />
  {/snippet}
</Dialog>
