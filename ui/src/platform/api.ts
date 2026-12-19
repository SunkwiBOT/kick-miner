import type { ArmKickLoginResponseType } from "../lib/bindings/ArmKickLoginResponseType";

export const PLATFORM_TAURI_COMMANDS = {
  ARM_KICK_LOGIN: "arm_kick_login",
  CANCEL_KICK_LOGIN: "cancel_kick_login",
} as const;

// ! This app's own commands, their arguments and answers, beside the kit's (`lib/api/tauri.ts`).
export type PlatformTauriCommandsType = {
  [PLATFORM_TAURI_COMMANDS.ARM_KICK_LOGIN]: { args: undefined; result: ArmKickLoginResponseType };
  [PLATFORM_TAURI_COMMANDS.CANCEL_KICK_LOGIN]: { args: undefined; result: null };
};

export type PlatformDesktopEventsType = Record<never, never>;
