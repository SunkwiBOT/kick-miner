import {
  fetchAppInfo,
  fetchAuthStatus,
  fetchSnapshot,
  fetchStartupProblem,
  onCloseRequested,
  sendCommand,
  subscribe,
} from "../api/client";
import { RECONNECT_DELAY_MAX_MS, RECONNECT_DELAY_MIN_MS } from "../api/api.constants";
import { isTauri } from "../api/tauri";
import type { UnsubscribeType } from "../api/tauri";
import type { CommandType } from "../bindings/CommandType";
import { ErrorApiMessage } from "../bindings/ErrorApiMessage";
import { EventKind } from "../bindings/EventKind";
import { forgetChannelLookups } from "../channels/channels.svelte";
import type { SnapshotType } from "../bindings/SnapshotType";
import { describeError, toApiError } from "../errors/errors.utils";
import { eventNotice } from "../events/event-text.utils";
import { shownEvent } from "../events/shown.svelte";
import { EVENT_KIND_LABELS } from "../events/labels.utils";
import { IconName } from "../icons.constants";
import { t } from "../i18n/i18n.svelte";
import { strong } from "../text.utils";
import { showNotice } from "../notifications/browser-notifications.svelte";
import { notifyUpdate } from "../updates/update-notification.utils";
import {
  forgetSavedSettings,
  keepPendingSettings,
  settingsPending,
  settleSettings,
} from "./account-settings.svelte";
import {
  activity,
  activityDelay,
  ActivityPace,
  ActivityState,
  livelier,
  onActivityChange,
  startActivityTimer,
} from "./activity.svelte";
import { app } from "./app.svelte";
import { overlay } from "./overlay.svelte";
import { keepPendingPreferences, preferencesPending, showPreferences } from "./preferences.svelte";
import { followSnapshotAccounts, followViewMemory, startRouting } from "./router";
import { SCROLL_IDLE_MS, scrolling } from "./scrolling";
import { closeSheets } from "./sheets";
import { showShared } from "./snapshot-share";
import { LIVE_EVENTS_MAX, RELOAD_WAIT_MS, SCROLL_HOLD_MAX_MS, ToastKind } from "./state.constants";
import { dismissToasts, toast } from "./toasts";
import { forgetViewMemory } from "./view-memory";
import { PLATFORM_EVENT_TOASTS, PLATFORM_LISTENERS, platformSignIn } from "../../platform/session";
import { logWarning } from "../errors/log.utils";

export const isDashboardLocked = (): boolean => !isTauri() && !app.auth.authorized;

export const isVaultLocked = (): boolean => app.snapshot?.vault.unlocked === false;

export const isLocked = (): boolean => isDashboardLocked() || isVaultLocked();

let pageBuild: string | null = null;
let stopReloadWait: (() => void) | undefined;
let heldSnapshot: SnapshotType | null = null;
let heldTimer: ReturnType<typeof setTimeout> | undefined;
let pushedAt = 0;
let unsubscribe: UnsubscribeType | null = null;

const busy = (): boolean =>
  overlay.unsaved ||
  settingsPending() ||
  preferencesPending() ||
  document.querySelector('[role="dialog"]') !== null;

// ! A dashboard tab open through an update keeps the old interface: it reloads once nothing is edited or saved, a toast offers it meanwhile.
const followServerBuild = (snapshot: SnapshotType): void => {
  const build = snapshot.build ?? snapshot.version;

  if (isTauri() || build === pageBuild) {
    return;
  }

  if (pageBuild === null) {
    pageBuild = build;

    return;
  }

  pageBuild = build;

  if (!busy()) {
    location.reload();

    return;
  }

  toast(ToastKind.INFO, t.dashboard_updated_title(), {
    description: t.dashboard_updated({ version: strong(snapshot.version) }),
    key: "dashboard-updated",
    action: { label: t.dashboard_reload(), icon: IconName.REFRESH, run: () => location.reload() },
  });

  stopReloadWait?.();
  stopReloadWait = startActivityTimer(
    RELOAD_WAIT_MS,
    () => {
      if (!busy()) {
        location.reload();
      }
    },
    ActivityPace.REFRESH,
  );
};

const applySnapshot = (snapshot: SnapshotType): void => {
  const opened = snapshot.vault.unlocked && app.snapshot?.vault.unlocked !== true;

  followServerBuild(snapshot);
  keepPendingPreferences(snapshot);
  keepPendingSettings(snapshot);
  showShared(snapshot);
  showPreferences(snapshot.settings);
  followSnapshotAccounts(snapshot);
  notifyUpdate(snapshot.update_available?.version);

  if (opened) {
    followViewMemory();
  }
};

const showSnapshot = (snapshot: SnapshotType): void => {
  clearTimeout(heldTimer);
  heldTimer = undefined;
  heldSnapshot = null;
  pushedAt = Date.now();
  applySnapshot(snapshot);
};

const applyHeld = (): void => {
  if (heldSnapshot) {
    showSnapshot(heldSnapshot);
  }
};

// ! What a sign-in in another window changes (the platform's, the site's): the user comes back to it.
const signInState = (snapshot: SnapshotType | null): string =>
  JSON.stringify([
    snapshot?.site_account.sign_in ?? null,
    snapshot?.site_account.connection.type ?? null,
    snapshot ? platformSignIn(snapshot) : null,
  ]);

// ! The latest one waits for the scroll to end, a slow scroll never piling up redraws.
const showAfterScroll = (): void => {
  heldTimer = undefined;

  if (scrolling() && Date.now() - pushedAt < SCROLL_HOLD_MAX_MS) {
    heldTimer = setTimeout(showAfterScroll, SCROLL_IDLE_MS);
  } else {
    applyHeld();
  }
};

// ! Pushed snapshots show at once in front, once the page stands still; behind another window at
// most one per slowed push interval; hidden, only the latest is kept for the return. A lock or an
// unlock and a sign-in's progress always show at once.
const receiveSnapshot = (snapshot: SnapshotType): void => {
  const delay = activityDelay(snapshot.limits.snapshot_push_ms, ActivityPace.REFRESH);

  if (
    (activity.state === ActivityState.ACTIVE && !scrolling()) ||
    app.snapshot?.vault.unlocked !== snapshot.vault.unlocked ||
    signInState(app.snapshot) !== signInState(snapshot)
  ) {
    showSnapshot(snapshot);

    return;
  }

  heldSnapshot = snapshot;

  if (activity.state === ActivityState.ACTIVE) {
    heldTimer ??= setTimeout(showAfterScroll, SCROLL_IDLE_MS);

    return;
  }

  if (delay !== null && heldTimer === undefined) {
    heldTimer = setTimeout(applyHeld, Math.max(0, pushedAt + delay - Date.now()));
  }
};

onActivityChange((state, previous) => {
  if (livelier(state, previous)) {
    applyHeld();
  } else if (state === ActivityState.HIDDEN) {
    clearTimeout(heldTimer);
    heldTimer = undefined;
  }
});

export const refresh = async (): Promise<void> => {
  try {
    showSnapshot(await fetchSnapshot());
  } catch (e: unknown) {
    reportFailure(e);
  }
};

// ! The toasts go too: a toast may name an account or reopen a dialog.
export const sessionEnded = (): void => {
  app.auth = { ...app.auth, authorized: false, checked: true };
  unsubscribe?.();
  unsubscribe = null;
  clearTimeout(heldTimer);
  heldTimer = undefined;
  heldSnapshot = null;
  app.snapshot = null;
  forgetViewMemory();
  forgetChannelLookups();
  app.liveEvents = [];
  app.statsCurveTarget = null;
  app.loginDialog = false;
  app.accountDialog = false;
  app.feedbackDialog = false;
  closeSheets();
  app.navDrawer = false;
  dismissToasts();
};

export const sessionEndedBy = (e: unknown): boolean => {
  if (toApiError(e).code !== ErrorApiMessage.UNAUTHORIZED) {
    return false;
  }

  sessionEnded();

  return true;
};

// ! False when a 401 ended the session instead: nothing is left to refresh.
export const reportFailure = (e: unknown): boolean => {
  if (sessionEndedBy(e)) {
    return false;
  }

  toast(ToastKind.ERROR, t.action_failed(), { description: describeError(e) });

  return true;
};

// ! An account command waits for the pending save, then drops the copy kept: some (`SET_ACCOUNT_SETTINGS`) change the settings.
export const run = async (command: CommandType, success?: string): Promise<boolean> => {
  try {
    if ("account_id" in command) {
      await settleSettings(command.account_id);
    }

    await sendCommand(command);

    if ("account_id" in command && forgetSavedSettings(command.account_id)) {
      await refresh();
    }

    if (success) {
      toast(ToastKind.SUCCESS, success);
    }

    return true;
  } catch (e: unknown) {
    reportFailure(e);

    return false;
  }
};

export const checkSession = async (): Promise<boolean> => {
  try {
    const status = await fetchAuthStatus();

    if (!status.authorized) {
      sessionEnded();
    }

    return true;
  } catch (e: unknown) {
    // ! A header session is re-checked on every reconnect (its own short
    // TTL forces one every few minutes): once the proxy can no longer
    // vouch for it, every retry fails the same way forever, so show the
    // lock or password screen instead of "Reconnecting…" with no way out.
    // A cookie or bearer session keeps retrying through an ordinary network
    // blip without ending early: only via_header distinguishes the two.
    if (app.auth.via_header) {
      sessionEnded();
    }

    return false;
  }
};

const TOAST_EVENT_KINDS: Partial<Record<EventKind, ToastKind>> = {
  [EventKind.DROP_CLAIMED]: ToastKind.SUCCESS,
  [EventKind.DROP_READY]: ToastKind.INFO,
  [EventKind.CAMPAIGN_READY]: ToastKind.INFO,
  [EventKind.DROP_UNLINKED]: ToastKind.INFO,
  [EventKind.CAMPAIGN_UNLINKED]: ToastKind.INFO,
  [EventKind.LOGIN_COMPLETED]: ToastKind.SUCCESS,
  [EventKind.LOGIN_REFRESHED]: ToastKind.SUCCESS,
  [EventKind.SESSION_EXPIRED]: ToastKind.ERROR,
  ...PLATFORM_EVENT_TOASTS,
};

// ! A server answers it only once signed in.
const loadAppInfo = async (): Promise<void> => {
  try {
    app.info = await fetchAppInfo();
  } catch (e: unknown) {
    logWarning("app details unavailable", e);
  }
};

export const connect = async (): Promise<void> => {
  // ! Read just above: only a reconnection reads the snapshot again.
  let reconnection = false;

  await refresh();
  void loadAppInfo();
  unsubscribe?.();
  unsubscribe = await subscribe({
    onSnapshot: receiveSnapshot,
    onEvent: (event) => {
      app.liveEvents = [event, ...app.liveEvents].slice(0, LIVE_EVENTS_MAX);

      if (event.kind === EventKind.UPDATE_AVAILABLE) {
        notifyUpdate(event.context.version);
      }

      const kind = TOAST_EVENT_KINDS[event.kind];

      if (kind === undefined) {
        return;
      }

      // ! One sentence: the account (its picture inline), what happened, and to what.
      const sentence = eventNotice(shownEvent(event));

      toast(kind, EVENT_KIND_LABELS[event.kind](), {
        description: sentence.text,
        links: sentence.links,
        people: sentence.people,
        categories: sentence.categories,
      });
    },
    onNotice: showNotice,
    onSessionEnded: sessionEnded,
    onConnection: (connected) => {
      app.connected = connected;

      if (connected && reconnection) {
        void refresh();
      } else if (connected) {
        reconnection = true;
      } else {
        void checkSession();
      }
    },
    ...PLATFORM_LISTENERS,
  });
};

let wakeAuthRead: (() => void) | null = null;

export const retryAuthRead = (): void => wakeAuthRead?.();

// ! A page that loaded without its API is unreachable, never locked: the password screen waits for
// one answer of the server. Read again with the push socket's backoff, or at once on « Try again ».
const readAuth = async (): Promise<void> => {
  let delay = RECONNECT_DELAY_MIN_MS;

  for (;;) {
    try {
      app.auth = { ...(await fetchAuthStatus()), checked: true };
      app.unreachable = false;

      return;
    } catch (e: unknown) {
      logWarning("server unreachable", e);
      app.unreachable = true;
      await new Promise<void>((resolve) => {
        const timer = setTimeout(resolve, delay);

        wakeAuthRead = () => {
          clearTimeout(timer);
          resolve();
        };
      });
      wakeAuthRead = null;
      delay = Math.min(delay * 2, RECONNECT_DELAY_MAX_MS);
    }
  }
};

export const start = async (): Promise<void> => {
  app.startupProblem = await fetchStartupProblem();

  if (app.startupProblem) {
    return;
  }

  startRouting();

  try {
    await onCloseRequested(() => {
      app.closeDialog = true;
    });
  } catch (e: unknown) {
    logWarning("desktop details unavailable", e);
  }

  await readAuth();

  if (app.auth.authorized) {
    await connect();
  }
};
