<script lang="ts">
  import { Card } from "$lib/components/ui/card";
  import { PauseScope } from "../../lib/accounts/account-state.constants";
  import { AccountStatus } from "../../lib/bindings/AccountStatus";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { number } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { app } from "../../lib/state/app.svelte";
  import { navigate } from "../../lib/state/router";
  import { PAGE_ICONS, Page } from "../../lib/state/state.constants";
  import { strong } from "../../lib/text.utils";
  import { accountAlert, accountStats } from "../../platform/accounts";
  import AccountActivity from "../AccountActivity.svelte";
  import FreePlacesNotice from "../FreePlacesNotice.svelte";
  import AccountHeading from "../ui/AccountHeading.svelte";
  import Notice from "../ui/Notice.svelte";
  import PauseControl from "../ui/PauseControl.svelte";
  import RichText from "../ui/RichText.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { MenuAlign } from "../ui/menu.constants";
  import type { Sortable } from "../ui/sortable.svelte";
  import { NoticeTone } from "../ui/ui.constants";
  import AccountPickGrip from "./AccountPickGrip.svelte";

  // ! `editing`: the « select / edit » mode, where the card shows its box and grip and drags.
  type HomeCardPropsType = {
    account: AccountSnapshotType;
    index: number;
    editing: boolean;
    sortable: Sortable<AccountSnapshotType>;
  };

  let { account: a, index, editing, sortable }: HomeCardPropsType = $props();

  const stats = $derived(
    [
      t.accounts_stats_drops({ dropCount: strong(number(a.stats.drops_claimed)) }),
      t.accounts_stats_points({ pointCount: strong(number(a.stats.points_earned)) }),
      t.accounts_stats_minutes({ watchedMinutes: strong(number(a.stats.minutes_watched)) }),
      ...accountStats(a),
    ].filter(Boolean),
  );

  const alert = $derived(accountAlert(a));
</script>

<Card class="min-w-0 gap-0 py-0">
  <header class="flex items-center gap-3 border-b px-5 py-4">
    {#if editing}<AccountPickGrip account={a} {index} {sortable} />{/if}
    <div class="min-w-0 flex-1">
      <AccountHeading account={a}>
        {#snippet help()}<FreePlacesNotice account={a} help />{/snippet}
        {#snippet actions()}
          {#if a.status === AccountStatus.LOGIN_REQUIRED}
            <TextButton
              label={t.accounts_login_again()}
              icon={IconName.LOG_IN}
              variant={ButtonVariant.PRIMARY}
              size={ButtonSize.MD}
              type={ButtonType.BUTTON}
              disabled={false}
              onclick={() => (app.loginDialog = true)}
            />
          {:else}
            <PauseControl accounts={[a]} scope={PauseScope.ACCOUNT} align={MenuAlign.RIGHT} />
          {/if}
          <TextButton
            label={t.home_open()}
            icon={PAGE_ICONS[Page.ACCOUNT]}
            variant={ButtonVariant.OUTLINE}
            size={ButtonSize.MD}
            type={ButtonType.BUTTON}
            disabled={false}
            onclick={() => navigate(Page.ACCOUNT, a.id)}
          />
        {/snippet}
      </AccountHeading>
    </div>
  </header>
  {#if alert}
    <div class="px-5 pt-4">
      <Notice tone={NoticeTone.DANGER} text={alert} />
    </div>
  {/if}
  <div class="flex flex-col">
    <AccountActivity account={a} slots={a.slots} notice={true} details={null} allRewards={false} />
  </div>
  <footer
    class="flex flex-wrap gap-x-4 gap-y-1 border-t bg-muted/60 px-5 py-3 text-hint text-muted-foreground tabular-nums"
  >
    {#each stats as line (line)}<RichText text={line} />{/each}
  </footer>
</Card>
