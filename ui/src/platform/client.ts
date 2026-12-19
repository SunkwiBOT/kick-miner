import type { ArmKickLoginResponseType } from "../lib/bindings/ArmKickLoginResponseType";
import { CommandName } from "../lib/bindings/CommandName";
import { TauriCommand } from "../lib/api/api.constants";
import { sendCommand, transport } from "../lib/api/client";
import { invoke, isTauri } from "../lib/api/tauri";

// ! This app's own requests, through the kit's transport (`lib/api/client.ts`).
export const armKickLogin = async (): Promise<ArmKickLoginResponseType> =>
  transport(TauriCommand.ARM_KICK_LOGIN, {});

export const disarmKickLogin = async (): Promise<void> => {
  if (isTauri()) {
    await invoke(TauriCommand.CANCEL_KICK_LOGIN);

    return;
  }

  await sendCommand({ command: CommandName.DISARM_KICK_LOGIN });
};
