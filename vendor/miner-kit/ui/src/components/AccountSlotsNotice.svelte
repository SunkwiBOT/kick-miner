<script lang="ts">
  import type { Snippet } from "svelte";

  import { ACCOUNT_STATE_ICONS } from "../lib/accounts/account-state.constants";
  import {
    masterLinks,
    openCampaignMasters,
    openPointsMaster,
  } from "../lib/accounts/farm-switches";
  import { userPaused } from "../lib/accounts/account-state.utils";
  import { idleSentence, placeFacts } from "../lib/accounts/places.utils";
  import { AccountState } from "../lib/bindings/AccountState";
  import { AccountStatus } from "../lib/bindings/AccountStatus";
  import type { AccountSnapshotType } from "../lib/bindings/AccountSnapshotType";
  import { IconName } from "../lib/icons.constants";
  import { t } from "../lib/i18n/i18n.svelte";
  import { app } from "../lib/state/app.svelte";
  import { navigate, navigateTab } from "../lib/state/router";
  import { ACCOUNT_POINTS_TAB_PARAM, AccountPointsTab } from "../lib/state/routes.constants";
  import { PAGE_ICONS, Page } from "../lib/state/state.constants";
  import { ticker } from "../lib/state/ticker.svelte";
  import { strong } from "../lib/text.utils";
  import { minutesToClock } from "../lib/time/quiet-window.utils";
  import { PLATFORM_PLACES } from "../platform/page-views";
  import FreePlacesNotice from "./FreePlacesNotice.svelte";
  import AccountStoppedAction from "./account/AccountStoppedAction.svelte";
  import Icon from "./ui/Icon.svelte";
  import Notice from "./ui/Notice.svelte";
  import OffNote from "./ui/OffNote.svelte";
  import RichText from "./ui/RichText.svelte";
  import TextButton from "./ui/TextButton.svelte";
  import TurnOnButton from "./ui/TurnOnButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "./ui/button.constants";
  import { NoticeTone } from "./ui/ui.constants";

  // ! What an account's places say when they are not all watched: paused, signed out, every farm
  // switch off, nothing to watch, or free points places, its texts following the switches and the
  // state. `alone`: no button beside it starts a stopped account again (the Home's rows have theirs).
  type AccountSlotsNoticePropsType = { account: AccountSnapshotType; alone?: boolean };

  let { account, alone = false }: AccountSlotsNoticePropsType = $props();

  const facts = $derived(placeFacts(account, PLATFORM_PLACES));
  const signedOut = $derived(account.status === AccountStatus.LOGIN_REQUIRED);
  const paused = $derived(userPaused(account.settings, ticker.now));
  const quietWindow = $derived(
    facts.paused && app.snapshot?.quiet_window_active ? app.snapshot.settings.quiet_window : null,
  );
  const idleOff = $derived(facts.unread ? null : (PLATFORM_PLACES.idleOff?.(account) ?? null));
</script>

{#snippet idle(icon: IconName, text: string, after?: Snippet)}
  <span class="shrink-0"><Icon name={icon} size={16} /></span>
  <span class="min-w-[min(100%,16rem)] flex-1"><RichText {text} />{@render after?.()}</span>
{/snippet}

{#snippet idleSwitch()}
  {#if idleOff}
    <span class="mt-1.5 flex flex-wrap items-center gap-2">
      <OffNote setting={idleOff.setting} onopen={idleOff.open} />
      <TurnOnButton onclick={idleOff.turnOn} />
    </span>
  {/if}
{/snippet}

{#if signedOut}
  {@render idle(ACCOUNT_STATE_ICONS[AccountState.ERROR], t.status_login_required())}
{:else if paused}
  {@render idle(ACCOUNT_STATE_ICONS[AccountState.PAUSED], t.activity_paused())}
{:else if quietWindow}
  {@render idle(
    ACCOUNT_STATE_ICONS[AccountState.PAUSED],
    t.quiet_window_active_hint({
      start: strong(minutesToClock(quietWindow.start_minutes)),
      end: strong(minutesToClock(quietWindow.end_minutes)),
    }),
  )}
{:else if account.slots.length === 0 && !facts.campaigns && !facts.points}
  <div class="w-full" data-farm-nothing>
    <Notice
      tone={NoticeTone.WARNING}
      title={t.overview_nothing_title()}
      text={PLATFORM_PLACES.farmNothing()}
      links={masterLinks(account.id)}
    >
      {#snippet actions()}
        <TextButton
          label={t.nav_account_drops()}
          icon={PAGE_ICONS[Page.ACCOUNT_DROPS]}
          variant={ButtonVariant.OUTLINE}
          size={ButtonSize.SM}
          type={ButtonType.BUTTON}
          disabled={false}
          onclick={() => openCampaignMasters(account.id)}
        />
        <TextButton
          label={t.nav_account_channel_points()}
          icon={PAGE_ICONS[Page.ACCOUNT_POINTS]}
          variant={ButtonVariant.OUTLINE}
          size={ButtonSize.SM}
          type={ButtonType.BUTTON}
          disabled={false}
          onclick={() => openPointsMaster(account.id)}
        />
      {/snippet}
    </Notice>
    {@render idleSwitch()}
  </div>
{:else if account.slots.length === 0}
  {@render idle(IconName.CLOCK, idleSentence(facts), idleSwitch)}
  <TextButton
    label={t.nav_account_drops()}
    icon={PAGE_ICONS[Page.ACCOUNT_DROPS]}
    variant={ButtonVariant.OUTLINE}
    size={ButtonSize.SM}
    type={ButtonType.BUTTON}
    disabled={false}
    onclick={() => navigate(Page.ACCOUNT_DROPS, account.id)}
  />
  <TextButton
    label={t.nav_account_channel_points()}
    icon={PAGE_ICONS[Page.ACCOUNT_POINTS]}
    variant={ButtonVariant.OUTLINE}
    size={ButtonSize.SM}
    type={ButtonType.BUTTON}
    disabled={false}
    onclick={() =>
      navigateTab(
        Page.ACCOUNT_POINTS,
        ACCOUNT_POINTS_TAB_PARAM,
        AccountPointsTab.STREAMERS,
        account.id,
      )}
  />
{:else}
  <FreePlacesNotice {account} />
{/if}
{#if alone && (signedOut || paused || quietWindow)}<AccountStoppedAction {account} />{/if}
