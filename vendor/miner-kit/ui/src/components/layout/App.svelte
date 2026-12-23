<script lang="ts">
  import { accountName } from "../../lib/accounts/account-name";
  import { TooltipProvider } from "$lib/components/ui/tooltip";
  import { isTauri } from "../../lib/api/tauri";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { noteActivity, noteReturn, watchSession } from "../../lib/state/autolock";
  import { loadCatalog, unbackedProgress } from "../../lib/catalogue/catalogue.svelte";
  import { closeBulk } from "../../lib/state/bulk.svelte";
  import { scaleAfter, scaleShortcut } from "../../lib/state/interface-scale";
  import { setPreference } from "../../lib/state/preferences.svelte";
  import { Page } from "../../lib/state/state.constants";
  import { account, app } from "../../lib/state/app.svelte";
  import { sidebar } from "../../lib/state/sidebar.svelte";
  import { isAccountPage, navigate } from "../../lib/state/router";
  import { closeSheets } from "../../lib/state/sheets";
  import { isDashboardLocked, isVaultLocked } from "../../lib/state/session";
  import { wideLayout } from "../../lib/state/viewport.svelte";
  import AccountDrops from "../account/AccountDrops.svelte";
  import AccountHistory from "../account/AccountHistory.svelte";
  import AccountOverview from "../account/AccountOverview.svelte";
  import AccountPoints from "../account/AccountPoints.svelte";
  import AccountSettings from "../account/AccountSettings.svelte";
  import ApplyToAccountsDialog from "../accounts/ApplyToAccountsDialog.svelte";
  import LoginDialog from "../accounts/LoginDialog.svelte";
  import AccountBanner from "../site-account/AccountBanner.svelte";
  import AccountSignInDialog from "../site-account/AccountSignInDialog.svelte";
  import SignedInToast from "../site-account/SignedInToast.svelte";
  import LoadingSkeleton from "../ui/LoadingSkeleton.svelte";
  import Catalogue from "../pages/Catalogue.svelte";
  import History from "../pages/History.svelte";
  import Home from "../pages/Home.svelte";
  import Settings from "../pages/Settings.svelte";
  import Stats from "../pages/Stats.svelte";
  import StreamerCurve from "../pages/StreamerCurve.svelte";
  import CloseDialog from "./CloseDialog.svelte";
  import ConnectionBanner from "./ConnectionBanner.svelte";
  import SkipLink from "./SkipLink.svelte";
  import FeedbackDialog from "../feedback/FeedbackDialog.svelte";
  import { LockKind } from "./layout.constants";
  import {
    PLATFORM_ACCOUNT_VIEWS,
    PLATFORM_DIALOGS,
    PLATFORM_PAGE_VIEWS,
    loadPlatformData,
  } from "../../platform/page-views";
  import { APP_TITLE } from "../../platform/platform.constants";
  import LockScreen from "./LockScreen.svelte";
  import SheetHost from "./SheetHost.svelte";
  import StarPromptDialog from "./StarPromptDialog.svelte";
  import WhatsNewDialog from "./WhatsNewDialog.svelte";
  import NavDrawer from "./NavDrawer.svelte";
  import Sidebar from "./Sidebar.svelte";
  import StartupProblem from "./StartupProblem.svelte";
  import Unreachable from "./Unreachable.svelte";
  import Spotlight from "../ui/Spotlight.svelte";
  import Toasts from "./Toasts.svelte";
  import Topbar from "./Topbar.svelte";

  const current = $derived(account(app.selectedAccount));

  const PlatformPage = $derived(PLATFORM_PAGE_VIEWS[app.page]?.component);
  const PlatformAccountPage = $derived(PLATFORM_ACCOUNT_VIEWS[app.page]?.component);

  const dashboardLocked = $derived(isDashboardLocked());
  const vaultLocked = $derived(isVaultLocked());

  const title = $derived.by(() => {
    switch (app.page) {
      case Page.HOME:
        return t.home_title();
      case Page.CATALOGUE:
        return t.catalogue_title();
      case Page.HISTORY:
        return t.history_title();
      case Page.STATS:
        return t.stats_title();
      case Page.STATS_STREAMER:
        return t.stats_curve_title();
      case Page.SETTINGS:
        return t.settings_title();
      default:
        return PLATFORM_PAGE_VIEWS[app.page]?.title() ?? (current ? accountName(current) : "");
    }
  });

  const section = $derived.by(() => {
    switch (app.page) {
      case Page.ACCOUNT_DROPS:
        return t.nav_account_drops();
      case Page.ACCOUNT_POINTS:
        return t.nav_account_channel_points();
      case Page.ACCOUNT_HISTORY:
        return t.nav_account_history();
      case Page.ACCOUNT_SETTINGS:
        return t.nav_account_settings();
      default:
        return PLATFORM_ACCOUNT_VIEWS[app.page]?.label() ?? null;
    }
  });

  $effect(() => {
    if (!isTauri()) {
      const full = section ? `${title} · ${section}` : title;

      document.title = full && !dashboardLocked ? `${full} · ${APP_TITLE}` : APP_TITLE;
    }
  });

  $effect(() => {
    if (dashboardLocked || vaultLocked) {
      closeBulk();
      app.loginDialog = false;
      app.accountDialog = false;
      app.feedbackDialog = false;
      closeSheets();
      app.navDrawer = false;
    }
  });

  // ! Unmounted when the window widens: left open, the drawer would reopen by itself at the next narrowing.
  $effect(() => {
    if (wideLayout.current) {
      app.navDrawer = false;
    }
  });

  $effect(() => {
    if (app.snapshot && !current && isAccountPage(app.page)) {
      navigate(Page.HOME);
    }
  });

  $effect(() => {
    if (app.snapshot?.vault.unlocked) {
      loadPlatformData(app.snapshot);
      void loadCatalog(app.snapshot.catalog.read_at, unbackedProgress(app.snapshot));
    }
  });

  // ! The desktop app's own zoom keys step its interface size setting, which a browser leaves to
  // its own zoom.
  const changeScale = (event: KeyboardEvent): void => {
    const snapshot = app.snapshot;
    const shortcut = isTauri() ? scaleShortcut(event) : null;

    if (!shortcut || !snapshot) {
      return;
    }

    event.preventDefault();

    const current = snapshot.settings.interface_scale;
    const next = scaleAfter(shortcut, current, snapshot.limits);

    if (next !== current) {
      void setPreference({ interface_scale: next });
    }
  };

  $effect(() => {
    // ! The server applies no idle limit to a header session either
    // (routes/auth.rs): nothing here would ever lock it, only flash a
    // warning that never fires.
    watchSession(
      !isTauri() && app.auth.authorized && !app.auth.via_header,
      app.snapshot?.settings.auto_lock ?? null,
    );
  });
</script>

<!-- ! The user's own activity keeps a dashboard session open; timers and the push channel never do. -->
<svelte:window
  onpointerdowncapture={noteActivity}
  onpointermovecapture={noteActivity}
  onkeydowncapture={noteActivity}
  onkeydown={changeScale}
  onwheelcapture={noteActivity}
  ontouchstartcapture={noteActivity}
/>
<svelte:document onvisibilitychange={noteReturn} onscrollcapture={noteActivity} />

<TooltipProvider>
  {#if app.startupProblem}
    <StartupProblem problem={app.startupProblem} />
  {:else if app.unreachable}
    <Unreachable />
  {:else if !app.auth.checked}
    <div class="grid h-full w-full place-items-center bg-background">
      <LoadingSkeleton rows={4} class="w-72" />
    </div>
  {:else if dashboardLocked}
    <LockScreen kind={LockKind.DASHBOARD} />
  {:else if vaultLocked}
    <LockScreen kind={LockKind.VAULT} />
  {:else}
    <!-- ! The banners span the whole window, above the sidebar and every page. -->
    <div class="flex h-full w-full flex-col">
      <SkipLink />
      <ConnectionBanner />
      <AccountBanner />
      <div
        class={[
          "grid min-h-0 w-full flex-1 grid-cols-[minmax(0,1fr)]",
          sidebar.rail ? "md:grid-cols-[64px_minmax(0,1fr)]" : "md:grid-cols-[248px_minmax(0,1fr)]",
        ]}
      >
        {#if wideLayout.current}<Sidebar collapsible={true} />{:else}<NavDrawer />{/if}
        <div class="flex h-full min-h-0 min-w-0 flex-col">
          <Topbar {title} {section} />
          {#if !app.snapshot}
            <div class="p-6"><LoadingSkeleton rows={8} class="max-w-3xl" /></div>
          {:else if app.page === Page.HOME}
            <Home snapshot={app.snapshot} />
          {:else if app.page === Page.CATALOGUE}
            <Catalogue snapshot={app.snapshot} />
          {:else if app.page === Page.HISTORY}
            <History snapshot={app.snapshot} />
          {:else if app.page === Page.STATS}
            <Stats snapshot={app.snapshot} />
          {:else if app.page === Page.STATS_STREAMER}
            <StreamerCurve snapshot={app.snapshot} />
          {:else if app.page === Page.SETTINGS}
            <Settings snapshot={app.snapshot} />
          {:else if PlatformPage}
            <PlatformPage snapshot={app.snapshot} />
          {:else if current}
            {#key current.id}
              {#if app.page === Page.ACCOUNT}
                <AccountOverview account={current} snapshot={app.snapshot} />
              {:else if app.page === Page.ACCOUNT_DROPS}
                <AccountDrops account={current} />
              {:else if app.page === Page.ACCOUNT_POINTS}
                <AccountPoints account={current} />
              {:else if app.page === Page.ACCOUNT_HISTORY}
                <AccountHistory account={current} />
              {:else if app.page === Page.ACCOUNT_SETTINGS}
                <AccountSettings account={current} snapshot={app.snapshot} />
              {:else if PlatformAccountPage}
                <PlatformAccountPage account={current} snapshot={app.snapshot} />
              {/if}
            {/key}
          {/if}
        </div>
      </div>
    </div>
    {#each PLATFORM_DIALOGS as PlatformDialog, index (index)}<PlatformDialog />{/each}
    <AccountSignInDialog />
    <SignedInToast />
    <LoginDialog />
    <ApplyToAccountsDialog />
    <StarPromptDialog />
    <WhatsNewDialog />
    <SheetHost />
  {/if}

  <CloseDialog />
  <FeedbackDialog />
  <Toasts />
  <Spotlight />
</TooltipProvider>
