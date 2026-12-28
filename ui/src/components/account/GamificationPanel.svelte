<script lang="ts">
  import GamificationCard from "./GamificationCard.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import Panel from "../ui/Panel.svelte";
  import RichText from "../ui/RichText.svelte";
  import TurnOnButton from "../ui/TurnOnButton.svelte";
  import { AccountStatus } from "../../lib/bindings/AccountStatus";
  import { accountEarning, userPaused } from "../../lib/accounts/account-state.utils";
  import { xpWatchOff } from "../../lib/accounts/xp-watch";
  import { t } from "../../lib/i18n/i18n.svelte";
  import type { AccountPanelPropsType } from "../../lib/state/page-views";
  import { ticker } from "../../lib/state/ticker.svelte";
  import { linkMarker } from "../../lib/text.utils";

  let { account, unread }: AccountPanelPropsType = $props();

  const followed = $derived(
    account.status !== AccountStatus.LOGIN_REQUIRED &&
      account.status !== AccountStatus.PAUSED &&
      !userPaused(account.settings, ticker.now),
  );

  // ! Said only while the account runs with nothing watched: paused or signed out, that is the reason.
  const xpOff = $derived(
    unread || account.slots.length > 0 || !followed ? null : xpWatchOff(account),
  );
</script>

<Panel title={t.gamification_title()}>
  {#if unread && account.gamification.level === undefined}
    <EmptyState text={unread} />
  {:else}
    {#if xpOff}
      <div class="flex flex-wrap items-center gap-2" data-xp-off>
        <p class="text-hint text-muted-foreground">
          <RichText
            text={t.gamification_xp_off({ setting: linkMarker(0) })}
            links={[{ label: xpOff.setting, open: xpOff.open, control: true }]}
          />
        </p>
        <TurnOnButton onclick={xpOff.turnOn} />
      </div>
    {/if}
    <GamificationCard
      gamification={account.gamification}
      {followed}
      watching={accountEarning(account, ticker.now) && account.slots.length > 0}
    />
  {/if}
</Panel>
