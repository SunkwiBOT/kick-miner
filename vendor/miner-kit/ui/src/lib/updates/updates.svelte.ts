import {
  applyUpdate,
  checkForUpdate,
  downloadUpdate,
  fetchFoundUpdate,
  onUpdateAvailable,
  onUpdateProgress,
  takeFailedUpdate,
} from "../api/client";
import { isTauri } from "../api/tauri";
import type { UnsubscribeType, UpdateProgressType } from "../api/tauri";
import type { AvailableUpdateType } from "../bindings/AvailableUpdateType";
import { ErrorApiMessage } from "../bindings/ErrorApiMessage";
import { describeCode, toApiError } from "../errors/errors.utils";
import { percent } from "../format.utils";
import { t } from "../i18n/i18n.svelte";
import { IconName } from "../icons.constants";
import { Page, ToastKind } from "../state/state.constants";
import { app } from "../state/app.svelte";
import { openSettingsCard } from "../state/section-spy.svelte";
import { isVaultLocked } from "../state/session";
import { dismissToast, logsAction, toast } from "../state/toasts";
import { strong } from "../text.utils";
import {
  IN_APP_UPDATE_PATHS,
  UPDATE_PATHS,
  UPDATE_TOAST_KEY,
  UpdateCheck,
  type UpdatePath,
  UpdateStage,
} from "./updates.constants";
import { logWarning } from "../errors/log.utils";

type UpdatesStateType = {
  check: UpdateCheck;
  available: AvailableUpdateType | null;
  stage: UpdateStage;
  progress: UpdateProgressType | null;
  confirming: boolean;
  reveal: boolean;
};

export const updates = $state<UpdatesStateType>({
  check: UpdateCheck.IDLE,
  available: null,
  stage: UpdateStage.IDLE,
  progress: null,
  confirming: false,
  reveal: false,
});

let offered: string | null = null;

export const availableUpdate = (): AvailableUpdateType | null =>
  updates.available ?? app.snapshot?.update_available ?? null;

export const availableVersion = (): string | null => availableUpdate()?.version ?? null;

export const updatePath = (): UpdatePath | null => {
  const kind = app.snapshot?.install_kind;

  return kind ? UPDATE_PATHS[kind] : null;
};

export const updatesInApp = (): boolean => {
  const path = updatePath();

  return path !== null && IN_APP_UPDATE_PATHS.has(path);
};

export const installStatus = (version: string): string | null => {
  const bold = strong(version);

  if (updates.stage === UpdateStage.INSTALLING) {
    return t.updates_restarting({ version: bold });
  }

  if (updates.stage === UpdateStage.DOWNLOADING) {
    const progress = updates.progress;

    return progress?.total
      ? t.updates_downloading_percent({
          version: bold,
          percent: strong(percent(progress.downloaded, progress.total)),
        })
      : t.updates_downloading({ version: bold });
  }

  return null;
};

export const checkUpdates = async (): Promise<void> => {
  if (updates.check === UpdateCheck.CHECKING || updates.stage !== UpdateStage.IDLE) {
    return;
  }

  updates.check = UpdateCheck.CHECKING;

  try {
    updates.available = await checkForUpdate();
    updates.check = updates.available ? UpdateCheck.AVAILABLE : UpdateCheck.CURRENT;
    offered = updates.available?.version ?? offered;
  } catch (e: unknown) {
    logWarning("the update check failed", e);
    updates.check = UpdateCheck.FAILED;
  }
};

export const askInstall = (): void => {
  const version = availableVersion();

  if (!isTauri() || isVaultLocked() || !version || updates.stage !== UpdateStage.IDLE) {
    return;
  }

  dismissToast(UPDATE_TOAST_KEY);

  updates.confirming = true;
};

const INSTALL_FAILURES_SAID: ReadonlySet<ErrorApiMessage> = new Set([
  ErrorApiMessage.UPDATE_SIGNATURE_REFUSED,
  ErrorApiMessage.UPDATE_INSTALL_FAILED,
  ErrorApiMessage.VAULT_LOCKED,
]);

const installFailure = (code: ErrorApiMessage): string => {
  if (code === ErrorApiMessage.NETWORK_ERROR) {
    return t.updates_download_failed();
  }

  return INSTALL_FAILURES_SAID.has(code) ? describeCode(code) : t.updates_install_failed();
};

// ! Bumped by a cancel: the download in flight then ends unseen, never installed.
let installRun = 0;

export const installUpdate = async (): Promise<void> => {
  const confirmed = availableVersion();

  if (!confirmed || isVaultLocked() || updates.stage !== UpdateStage.IDLE) {
    return;
  }

  const run = ++installRun;

  updates.stage = UpdateStage.DOWNLOADING;
  updates.progress = null;

  let stopProgress: UnsubscribeType | null = null;

  try {
    stopProgress = await onUpdateProgress((progress) => {
      if (run === installRun) {
        updates.progress = progress;
      }
    });

    const downloaded = await downloadUpdate();

    if (run !== installRun) {
      return;
    }

    // ! A newer version found since the confirmation is confirmed first, never installed unseen.
    if (downloaded.version !== confirmed) {
      updates.available = downloaded;
      updates.stage = UpdateStage.IDLE;

      return;
    }

    updates.stage = UpdateStage.INSTALLING;
    await applyUpdate(downloaded.version);
  } catch (e: unknown) {
    if (run !== installRun) {
      return;
    }

    logWarning("the update could not be installed", e);
    updates.stage = UpdateStage.IDLE;
    updates.confirming = false;

    const { code } = toApiError(e);

    toast(ToastKind.ERROR, t.updates_failed_restarted_title(), {
      description: installFailure(code),
      action: logsAction(code),
      key: UPDATE_TOAST_KEY,
    });
  } finally {
    stopProgress?.();
  }
};

// ! Only the download can be cancelled: once installing, the app is already restarting.
export const cancelInstall = (): void => {
  updates.confirming = false;

  if (updates.stage === UpdateStage.DOWNLOADING) {
    installRun += 1;
    updates.stage = UpdateStage.IDLE;
    updates.progress = null;
  }
};

export const showUpdate = (): void => {
  updates.reveal = true;
  openSettingsCard(Page.SETTINGS);
};

const offer = (found: AvailableUpdateType): void => {
  if (updates.stage !== UpdateStage.IDLE) {
    return;
  }

  updates.available = found;
  updates.check = UpdateCheck.AVAILABLE;

  if (offered === found.version) {
    return;
  }

  offered = found.version;

  if (isVaultLocked()) {
    toast(ToastKind.INFO, t.updates_available_title(), {
      description: t.updates_available_locked({ version: strong(found.version) }),
      key: UPDATE_TOAST_KEY,
    });

    return;
  }

  toast(ToastKind.INFO, t.updates_available_title(), {
    description: t.updates_available({ version: strong(found.version) }),
    key: UPDATE_TOAST_KEY,
    action: { label: t.updates_install(), icon: IconName.IMPORT, run: askInstall },
  });
};

const sayFailedUpdate = async (): Promise<void> => {
  try {
    const failed = await takeFailedUpdate();

    if (failed) {
      toast(ToastKind.ERROR, t.updates_failed_restarted_title(), {
        description: t.updates_failed_restarted({ version: strong(failed.version) }),
      });
    }
  } catch (e: unknown) {
    logWarning("the failed update was not read", e);
  }
};

export const followUpdates = async (): Promise<void> => {
  if (!isTauri() || app.startupProblem) {
    return;
  }

  await sayFailedUpdate();

  try {
    await onUpdateAvailable(offer);

    const found = await fetchFoundUpdate();

    if (found) {
      offer(found);
    }
  } catch (e: unknown) {
    logWarning("the updates are not followed", e);
  }
};
